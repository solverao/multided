<script lang="ts">
	import { invoke } from "@tauri-apps/api/core";
	import { open } from "@tauri-apps/plugin-dialog";
	import { listen } from "@tauri-apps/api/event";
	import { iconMap } from "$lib/icons";
	import { onDestroy } from "svelte";

	interface ScanStats {
		files_found: number;
		files_processed: number;
		files_indexed: number;
		files_skipped: number;
		files_duplicate: number;
		bytes_processed: number;
		images: number;
		videos: number;
		audios: number;
		models_3d: number;
		archives: number;
		others: number;
	}

	interface ScanProgress {
		files_found: number;
		files_processed: number;
		bytes_processed: number;
		current_file: string;
		phase: string;
	}

	interface ScanResult {
		stats: ScanStats;
		path: string;
		duration_secs: number;
	}

	let dirPath = $state("");
	let recursive = $state(true);
	let noArchives = $state(false);
	let categoryId = $state<number | null>(null);
	let categories = $state<{ id: number; name: string }[]>([]);

	interface CategoryTree { id: number; name: string; children: CategoryTree[] }
	function flattenCats(root: CategoryTree[]): { id: number; name: string }[] {
		let result: { id: number; name: string }[] = [];
		for (const c of root) {
			result.push({ id: c.id, name: c.name });
			if (c.children) result = result.concat(flattenCats(c.children));
		}
		return result;
	}
	let scanning = $state(false);
	let progress = $state<ScanProgress | null>(null);
	let result = $state<ScanResult | null>(null);
	let error = $state<string | null>(null);
	let unlisten: (() => void)[] = [];

	async function browseDirectory() {
		const selected = await open({ directory: true, multiple: false });
		if (selected && typeof selected === "string") dirPath = selected;
	}

	async function loadCategories() { try { const tree = await invoke<CategoryTree[]>("get_categories"); categories = flattenCats(tree); } catch (_) {} }

	$effect(() => { loadCategories(); });

	async function startScan() {
		if (!dirPath) return;
		error = null;
		result = null;
		progress = null;
		scanning = true;

		try {
			const unlistenProgress = await listen<ScanProgress>("scan:progress", (event) => {
				progress = event.payload;
			});
			const unlistenComplete = await listen<ScanResult>("scan:complete", (event) => {
				result = event.payload;
				scanning = false;
			});
			unlisten = [unlistenProgress, unlistenComplete];

			await invoke("scan_directory", {
				options: {
					path: dirPath,
					recursive,
					noArchives,
					categoryId,
				},
			});
		} catch (e) {
			error = String(e);
			scanning = false;
		}
	}

	async function cancelScan() {
		try {
			await invoke("cancel_scan");
		} catch (e) {
			console.error("Cancel error:", e);
		}
	}

	function formatBytes(bytes: number): string {
		if (bytes === 0) return "0 B";
		const units = ["B", "KB", "MB", "GB", "TB"];
		const i = Math.floor(Math.log(bytes) / Math.log(1024));
		return (bytes / Math.pow(1024, i)).toFixed(i > 0 ? 1 : 0) + " " + units[i];
	}

	function formatDuration(secs: number): string {
		if (secs < 60) return `${secs.toFixed(1)}s`;
		const mins = Math.floor(secs / 60);
		const sec = Math.round(secs % 60);
		return `${mins}m ${sec}s`;
	}

	function percent(): number {
		if (!progress || progress.files_found === 0) return 0;
		return Math.min(100, (progress.files_processed / progress.files_found) * 100);
	}

	onDestroy(() => {
		unlisten.forEach(fn => fn());
	});
</script>

<div class="max-w-3xl mx-auto">
	<h1 class="text-2xl font-bold text-app-text mb-1">Escanear directorio</h1>
	<p class="text-app-text-dim text-sm mb-8">
		Indexa recursivamente archivos multimedia en un directorio. Se extraerán metadatos,
		se detectarán duplicados por contenido y se generarán hashes de verificación.
	</p>

	<div class="bg-app-surface border border-app-border rounded-xl p-6 space-y-5">
		{#if !scanning && !result}
			<div class="space-y-4">
				<div>
					<label for="dir-path" class="block text-sm font-medium text-app-text mb-1.5">Directorio</label>
					<div class="flex gap-2">
						<input
							id="dir-path"
							type="text"
							bind:value={dirPath}
							placeholder="/ruta/al/directorio"
							class="flex-1 px-3 py-2 bg-app-bg border border-app-border rounded-lg text-sm text-app-text placeholder:text-app-text-dim/50 focus:outline-none focus:border-app-accent transition-colors"
						/>
						<button
							onclick={browseDirectory}
							class="px-4 py-2 bg-app-accent/10 text-app-accent border border-app-accent/20 rounded-lg text-sm font-medium hover:bg-app-accent/20 transition-colors"
						>
							Examinar
						</button>
					</div>
				</div>

				<div class="flex gap-6">
					<label class="flex items-center gap-2.5 cursor-pointer text-sm text-app-text">
						<input type="checkbox" bind:checked={recursive} class="rounded border-app-border bg-app-bg accent-app-accent" /> Recursivo
					</label>
					<label class="flex items-center gap-2.5 cursor-pointer text-sm text-app-text">
						<input type="checkbox" bind:checked={noArchives} class="rounded border-app-border bg-app-bg accent-app-accent" /> Omitir comprimidos
					</label>
				</div>

				<div>
					<label for="scan-category" class="block text-sm font-medium text-app-text mb-1.5">Categoría (opcional)</label>
					<select id="scan-category" bind:value={categoryId} class="w-64 px-3 py-2 bg-app-bg border border-app-border rounded-lg text-sm text-app-text focus:outline-none focus:border-app-accent">
						<option value={null}>Sin categoría</option>
						{#each categories as c}
							<option value={c.id}>{c.name}</option>
						{/each}
					</select>
				</div>
			</div>

			<div class="flex items-center gap-3 pt-2">
				<button
					onclick={startScan}
					disabled={!dirPath}
					class="px-6 py-2.5 bg-app-accent text-white rounded-lg text-sm font-semibold hover:bg-app-accent/90 disabled:opacity-40 disabled:cursor-not-allowed transition-all duration-200"
				>
					Iniciar escaneo
				</button>
				{#if error}
					<span class="text-red-400 text-sm">{error}</span>
				{/if}
			</div>
		{:else if scanning}
			<div class="space-y-5">
				<div class="flex items-center justify-between">
					<span class="text-sm font-medium text-app-text">
						{#if progress?.phase === "walking"}
							Recorriendo directorio...
						{:else if progress?.phase === "processing"}
							Procesando archivos...
						{:else if progress?.phase === "indexing"}
							Indexando en base de datos...
						{:else}
							Escaneando...
						{/if}
					</span>
					<button
						onclick={cancelScan}
						class="px-3 py-1.5 text-xs font-medium text-red-400 hover:text-red-300 border border-red-400/30 hover:border-red-400/50 rounded-md transition-colors"
					>
						Cancelar
					</button>
				</div>

				<div class="space-y-2">
					<div class="w-full h-2 bg-app-bg rounded-full overflow-hidden">
						<div
							class="h-full bg-app-accent rounded-full transition-all duration-300"
							style="width: {percent()}%"
						></div>
					</div>
					<div class="flex justify-between text-xs text-app-text-dim">
						<span>{progress?.files_processed ?? 0} / {progress?.files_found ?? 0} archivos</span>
						<span>{percent().toFixed(1)}%</span>
					</div>
				</div>

				{#if progress?.current_file}
					<div class="text-xs text-app-text-dim truncate bg-app-bg rounded-lg px-3 py-2 border border-app-border/50">
						<span class="text-app-text-dim/60">Actual: </span>
						{progress.current_file}
					</div>
				{/if}

				<div class="grid grid-cols-3 gap-3 text-center">
					<div class="bg-app-bg rounded-lg px-3 py-2 border border-app-border/50">
						<div class="text-lg font-bold text-app-accent">{progress?.files_found ?? 0}</div>
						<div class="text-[10px] text-app-text-dim uppercase tracking-wider">Encontrados</div>
					</div>
					<div class="bg-app-bg rounded-lg px-3 py-2 border border-app-border/50">
						<div class="text-lg font-bold text-app-accent">{progress?.files_processed ?? 0}</div>
						<div class="text-[10px] text-app-text-dim uppercase tracking-wider">Procesados</div>
					</div>
					<div class="bg-app-bg rounded-lg px-3 py-2 border border-app-border/50">
						<div class="text-lg font-bold text-app-accent">{formatBytes(progress?.bytes_processed ?? 0)}</div>
						<div class="text-[10px] text-app-text-dim uppercase tracking-wider">Bytes</div>
					</div>
				</div>
			</div>
		{:else if result}
			<div class="space-y-6">
				<div class="flex items-center gap-3">
					<span class="w-10 h-10 rounded-full bg-green-500/15 flex items-center justify-center">
						<svelte:component this={iconMap.check} class="size-5 text-green-500" />
					</span>
					<div>
						<div class="text-sm font-semibold text-app-text">Escaneo completado</div>
						<div class="text-xs text-app-text-dim">{formatDuration(result.duration_secs)} &middot; {result.path}</div>
					</div>
				</div>

				<div class="grid grid-cols-2 sm:grid-cols-4 gap-3">
					<div class="bg-app-bg rounded-lg px-3 py-2.5 border border-app-border/50 text-center">
						<div class="text-lg font-bold text-app-accent">{result.stats.files_indexed}</div>
						<div class="text-[10px] text-app-text-dim uppercase tracking-wider">Indexados</div>
					</div>
					<div class="bg-app-bg rounded-lg px-3 py-2.5 border border-app-border/50 text-center">
						<div class="text-lg font-bold text-app-accent">{result.stats.files_duplicate}</div>
						<div class="text-[10px] text-app-text-dim uppercase tracking-wider">Duplicados</div>
					</div>
					<div class="bg-app-bg rounded-lg px-3 py-2.5 border border-app-border/50 text-center">
						<div class="text-lg font-bold text-app-accent">{formatBytes(result.stats.bytes_processed)}</div>
						<div class="text-[10px] text-app-text-dim uppercase tracking-wider">Total</div>
					</div>
					<div class="bg-app-bg rounded-lg px-3 py-2.5 border border-app-border/50 text-center">
						<div class="text-lg font-bold text-app-accent">{formatDuration(result.duration_secs)}</div>
						<div class="text-[10px] text-app-text-dim uppercase tracking-wider">Duración</div>
					</div>
				</div>

				<div class="grid grid-cols-3 sm:grid-cols-6 gap-2">
					<div class="text-center">
						<div class="text-sm font-bold text-app-text">{result.stats.images}</div>
						<div class="text-[10px] text-app-text-dim">Imágenes</div>
					</div>
					<div class="text-center">
						<div class="text-sm font-bold text-app-text">{result.stats.videos}</div>
						<div class="text-[10px] text-app-text-dim">Videos</div>
					</div>
					<div class="text-center">
						<div class="text-sm font-bold text-app-text">{result.stats.audios}</div>
						<div class="text-[10px] text-app-text-dim">Audio</div>
					</div>
					<div class="text-center">
						<div class="text-sm font-bold text-app-text">{result.stats.models_3d}</div>
						<div class="text-[10px] text-app-text-dim">3D</div>
					</div>
					<div class="text-center">
						<div class="text-sm font-bold text-app-text">{result.stats.archives}</div>
						<div class="text-[10px] text-app-text-dim">Comprimidos</div>
					</div>
					<div class="text-center">
						<div class="text-sm font-bold text-app-text">{result.stats.others}</div>
						<div class="text-[10px] text-app-text-dim">Otros</div>
					</div>
				</div>

				<div class="flex gap-3 pt-2">
					<button
						onclick={() => { result = null; error = null; progress = null; }}
						class="px-6 py-2.5 bg-app-accent text-white rounded-lg text-sm font-semibold hover:bg-app-accent/90 transition-colors"
					>
						Nuevo escaneo
					</button>
					<a
						href="/archive"
						class="px-6 py-2.5 bg-app-bg border border-app-border text-app-text rounded-lg text-sm font-medium hover:bg-app-hover transition-colors inline-flex items-center"
					>
						Ver listado
					</a>
				</div>
			</div>
		{/if}
	</div>
</div>
