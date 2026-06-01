<script lang="ts">
	import { invoke } from "@tauri-apps/api/core";
	import { listen } from "@tauri-apps/api/event";
	import { iconMap } from "$lib/icons";
	import { onDestroy } from "svelte";

	let filter = $state("all");
	let size = $state(256);
	let quality = $state(85);
	let force = $state(false);
	let running = $state(false);
	let progress = $state({ done: 0, total: 0, generated: 0, skipped: 0, errors: 0 });
	let result = $state<{ total: number; generated: number; skipped: number; errors: number } | null>(null);
	let error = $state<string | null>(null);
	let unlisten: (() => void)[] = [];

	const filters = [
		{ label: "Todos", value: "all" },
		{ label: "Imágenes", value: "imagen" },
		{ label: "Videos", value: "video" },
		{ label: "3D", value: "3d" },
	];

	async function start() {
		error = null;
		result = null;
		running = true;

		try {
			const u1 = await listen<{ done: number; total: number; generated: number; skipped: number; errors: number }>("thumb:progress", (e) => {
				progress = e.payload;
			});
			unlisten = [u1];

			const res = await invoke("generate_thumbnails", {
				input: {
					tipo: filter === "all" ? null : filter,
					size,
					quality,
					force,
				},
			});
			result = res as any;
		} catch (e) {
			error = String(e);
		} finally {
			running = false;
		}
	}

	function pct() {
		if (progress.total === 0) return 0;
		return Math.min(100, (progress.done / progress.total) * 100);
	}

	onDestroy(() => unlisten.forEach(f => f()));
</script>

<div class="max-w-3xl mx-auto">
	<h1 class="text-2xl font-bold text-app-text mb-1">Generar thumbnails</h1>
	<p class="text-app-text-dim text-sm mb-8">
		Genera miniaturas para imágenes, videos y modelos 3D indexados.
		Se requiere ffmpeg para video y stl-thumb para modelos 3D (opcional).
	</p>

	<div class="bg-app-surface border border-app-border rounded-xl p-6 space-y-5">
		{#if !running && !result}
			<div class="space-y-4">
				<div>
					<label class="block text-sm font-medium text-app-text mb-1.5">Tipo de archivo</label>
					<div class="flex gap-2 flex-wrap">
						{#each filters as f}
							<button
								onclick={() => filter = f.value}
								class="px-3 py-1.5 rounded-md text-xs font-medium border transition-colors {filter === f.value ? 'bg-app-accent/15 border-app-accent text-app-accent' : 'bg-app-bg border-app-border text-app-text hover:border-app-accent/30'}"
							>
								{f.label}
							</button>
						{/each}
					</div>
				</div>

				<div class="grid grid-cols-2 gap-4">
					<div>
						<label for="thumb-size" class="block text-sm font-medium text-app-text mb-1.5">Tamaño (px)</label>
						<input
							id="thumb-size"
							type="number"
							bind:value={size}
							min="64" max="1024" step="64"
							class="w-full px-3 py-2 bg-app-bg border border-app-border rounded-lg text-sm focus:outline-none focus:border-app-accent"
						/>
					</div>
					<div>
						<label for="thumb-quality" class="block text-sm font-medium text-app-text mb-1.5">Calidad JPEG</label>
						<input
							id="thumb-quality"
							type="number"
							bind:value={quality}
							min="10" max="100" step="5"
							class="w-full px-3 py-2 bg-app-bg border border-app-border rounded-lg text-sm focus:outline-none focus:border-app-accent"
						/>
					</div>
				</div>

				<label class="flex items-center gap-2.5 cursor-pointer text-sm text-app-text">
					<input type="checkbox" bind:checked={force} class="rounded border-app-border accent-app-accent" />
					Forzar regeneración (sobrescribir existentes)
				</label>
			</div>

			<button
				onclick={start}
				class="px-6 py-2.5 bg-app-accent text-white rounded-lg text-sm font-semibold hover:bg-app-accent/90 transition-colors"
			>
				Generar thumbnails
			</button>
		{:else if running}
			<div class="space-y-4">
				<div class="flex items-center justify-between">
					<span class="text-sm font-medium text-app-text">Generando thumbnails...</span>
				</div>
				<div class="w-full h-2 bg-app-bg rounded-full overflow-hidden">
					<div class="h-full bg-app-accent rounded-full transition-all duration-300" style="width: {pct()}%"></div>
				</div>
				<div class="flex justify-between text-xs text-app-text-dim">
					<span>{progress.done} / {progress.total}</span>
					<span>{pct().toFixed(1)}%</span>
				</div>
				<div class="grid grid-cols-3 gap-3 text-center">
					<div class="bg-app-bg rounded-lg px-3 py-2 border border-app-border/50">
						<div class="text-lg font-bold text-emerald-400">{progress.generated}</div>
						<div class="text-[10px] text-app-text-dim">Generados</div>
					</div>
					<div class="bg-app-bg rounded-lg px-3 py-2 border border-app-border/50">
						<div class="text-lg font-bold text-app-text-dim">{progress.skipped}</div>
						<div class="text-[10px] text-app-text-dim">Existentes</div>
					</div>
					<div class="bg-app-bg rounded-lg px-3 py-2 border border-app-border/50">
						<div class="text-lg font-bold text-red-400">{progress.errors}</div>
						<div class="text-[10px] text-app-text-dim">Errores</div>
					</div>
				</div>
			</div>
		{:else if result}
			<div class="space-y-5">
				<div class="flex items-center gap-3">
					<span class="w-10 h-10 rounded-full bg-green-500/15 flex items-center justify-center">
						<svelte:component this={iconMap.check} class="size-5 text-green-500" />
					</span>
					<div>
						<div class="text-sm font-semibold text-app-text">Thumbnails generados</div>
						<div class="text-xs text-app-text-dim">{result.total} archivos procesados</div>
					</div>
				</div>
				<div class="grid grid-cols-3 gap-3">
					<div class="bg-app-bg rounded-lg px-3 py-2.5 border border-app-border/50 text-center">
						<div class="text-lg font-bold text-emerald-400">{result.generated}</div>
						<div class="text-[10px] text-app-text-dim">Generados</div>
					</div>
					<div class="bg-app-bg rounded-lg px-3 py-2.5 border border-app-border/50 text-center">
						<div class="text-lg font-bold text-app-text-dim">{result.skipped}</div>
						<div class="text-[10px] text-app-text-dim">Ya existían</div>
					</div>
					<div class="bg-app-bg rounded-lg px-3 py-2.5 border border-app-border/50 text-center">
						<div class="text-lg font-bold text-red-400">{result.errors}</div>
						<div class="text-[10px] text-app-text-dim">Fallos</div>
					</div>
				</div>
				<button
					onclick={() => { result = null; progress = { done: 0, total: 0, generated: 0, skipped: 0, errors: 0 }; }}
					class="px-6 py-2.5 bg-app-accent text-white rounded-lg text-sm font-semibold hover:bg-app-accent/90 transition-colors"
				>
					Generar más
				</button>
			</div>
		{/if}
		{#if error}
			<p class="text-red-400 text-sm mt-2">{error}</p>
		{/if}
	</div>
</div>
