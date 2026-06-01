<script lang="ts">
	import { invoke } from "@tauri-apps/api/core";
	import { goto } from "$app/navigation";
	import { iconMap } from "$lib/icons";

	interface SimilarFile {
		archive_id: number;
		archive_name: string;
		blob_id: number;
		checksum: string;
		phash?: string;
		path: string;
		size: number;
		width?: number;
		height?: number;
	}

	interface SimilarGroup {
		files: SimilarFile[];
	}

	interface SimilarAudioFile {
		archive_id: number;
		archive_name: string;
		blob_id: number;
		checksum: string;
		duration_secs?: number;
		bitrate_kbps?: number;
	}

	interface SimilarAudioGroup {
		title?: string;
		artist?: string;
		files: SimilarAudioFile[];
	}

	let tab = $state<"images" | "audio">("images");
	let threshold = $state(10);
	let imageGroups = $state<SimilarGroup[]>([]);
	let audioGroups = $state<SimilarAudioGroup[]>([]);
	let loading = $state(false);
	let error = $state<string | null>(null);

	async function searchSimilarImages() {
		loading = true;
		error = null;
		try {
			imageGroups = await invoke("find_similar_images", { threshold });
		} catch (e) {
			error = String(e);
		} finally {
			loading = false;
		}
	}

	async function searchSimilarAudio() {
		loading = true;
		error = null;
		try {
			audioGroups = await invoke("find_similar_audio");
		} catch (e) {
			error = String(e);
		} finally {
			loading = false;
		}
	}

	function switchTab(t: "images" | "audio") {
		tab = t;
		error = null;
	}

	function formatSize(bytes: number): string {
		if (bytes === 0) return "0 B";
		const units = ["B", "KB", "MB", "GB"];
		const i = Math.floor(Math.log(bytes) / Math.log(1024));
		return (bytes / Math.pow(1024, i)).toFixed(i > 0 ? 1 : 0) + " " + units[i];
	}

	function formatDuration(secs?: number): string {
		if (!secs) return "";
		const m = Math.floor(secs / 60);
		const s = Math.floor(secs % 60);
		return `${m}:${s.toString().padStart(2, "0")}`;
	}

	async function deleteArchive(id: number, name: string) {
		const ok = await confirm(`¿Eliminar "${name}"?`);
		if (!ok) return;
		try {
			await invoke("delete_archive", { id });
			imageGroups = imageGroups.map(g => ({
				files: g.files.filter(f => f.archive_id !== id),
			})).filter(g => g.files.length > 1);
			audioGroups = audioGroups.map(g => ({
				title: g.title,
				artist: g.artist,
				files: g.files.filter(f => f.archive_id !== id),
			})).filter(g => g.files.length > 1);
		} catch (e) {
			error = String(e);
		}
	}

	async function deleteGroup(files: { archive_id: number; archive_name: string }[]) {
		const names = files.slice(1).map(f => `"${f.archive_name}"`).join(", ");
		const ok = await confirm(`¿Eliminar ${files.length - 1} duplicados de este grupo?\n\nConservar: "${files[0].archive_name}"\nEliminar: ${names}`);
		if (!ok) return;
		try {
			for (const f of files.slice(1)) {
				await invoke("delete_archive", { id: f.archive_id });
			}
			imageGroups = imageGroups.map(g => ({
				files: g.files.filter(f => f.archive_id === files[0].archive_id),
			})).filter(g => g.files.length > 1);
			audioGroups = audioGroups.map(g => ({
				title: g.title,
				artist: g.artist,
				files: g.files.filter(f => f.archive_id === files[0].archive_id),
			})).filter(g => g.files.length > 1);
		} catch (e) {
			error = String(e);
		}
	}
</script>

<div class="max-w-3xl mx-auto">
	<h1 class="text-2xl font-bold text-app-text mb-1">Similitudes y duplicados</h1>
	<p class="text-app-text-dim text-sm mb-8">
		Detecta archivos visual o tonalmente similares. Las imágenes se comparan por hash perceptual (dHash)
		y el audio por coincidencia de título + artista.
	</p>

	<div class="bg-app-surface border border-app-border rounded-xl p-6 space-y-5">
		<div class="flex gap-1 bg-app-bg rounded-lg p-1">
			<button
				onclick={() => switchTab("images")}
				class="flex-1 px-4 py-2 rounded-md text-sm font-medium transition-colors {tab === 'images' ? 'bg-app-accent/15 text-app-accent shadow-sm' : 'text-app-text-dim hover:text-app-text'}"
			>
				Imágenes similares
			</button>
			<button
				onclick={() => switchTab("audio")}
				class="flex-1 px-4 py-2 rounded-md text-sm font-medium transition-colors {tab === 'audio' ? 'bg-app-accent/15 text-app-accent shadow-sm' : 'text-app-text-dim hover:text-app-text'}"
			>
				Audio duplicado
			</button>
		</div>

		{#if tab === "images"}
			<div class="space-y-4">
				<div class="flex items-end gap-3">
					<div class="flex-1">
						<label for="threshold" class="block text-sm font-medium text-app-text mb-1.5">Umbral Hamming (0=idéntico, 10=muy similar)</label>
						<input
							id="threshold"
							type="range"
							bind:value={threshold}
							min="0" max="20" step="1"
							class="w-full accent-app-accent"
						/>
						<div class="text-xs text-app-text-dim mt-1">Valor: {threshold}</div>
					</div>
					<button
						onclick={searchSimilarImages}
						disabled={loading}
						class="px-6 py-2 bg-app-accent text-white rounded-lg text-sm font-semibold hover:bg-app-accent/90 disabled:opacity-40 transition-colors"
					>
						{loading ? "Buscando..." : "Buscar"}
					</button>
				</div>

				{#if imageGroups.length > 0}
					<div class="text-sm text-app-text-dim mb-2">
						{imageGroups.length} grupo{imageGroups.length !== 1 ? "s" : ""} encontrado{imageGroups.length !== 1 ? "s" : ""}
					</div>
					<div class="space-y-3">
						{#each imageGroups as group}
							<div class="bg-app-bg border border-app-border/50 rounded-lg p-4">
								<div class="flex items-center justify-between mb-3">
									<div class="text-xs text-app-text-dim">{group.files.length} imágenes similares</div>
									{#if group.files.length > 1}
										<button
											onclick={() => deleteGroup(group.files)}
											class="text-[10px] text-red-400 hover:text-red-300 border border-red-400/20 hover:border-red-400/40 px-2 py-0.5 rounded transition-colors"
										>
											Eliminar duplicados
										</button>
									{/if}
								</div>
								<div class="grid grid-cols-2 sm:grid-cols-3 gap-2">
									{#each group.files as file}
										<div class="bg-app-surface border border-app-border/30 rounded-lg p-2.5 text-xs relative group/card cursor-pointer" onclick={() => goto(`/archive/${file.archive_id}`)} onkeydown={() => {}} role="button" tabindex="0">
											<div class="font-medium text-app-text truncate mb-1">{file.archive_name}</div>
											<div class="text-app-text-dim space-y-0.5">
												{#if file.width && file.height}
													<div>{file.width}x{file.height}px</div>
												{/if}
												<div>{formatSize(file.size)}</div>
												<div class="truncate text-[10px] opacity-60">{file.phash?.slice(0, 8)}...</div>
											</div>
											<button
												onclick={(e: MouseEvent) => { e.stopPropagation(); deleteArchive(file.archive_id, file.archive_name); }}
												class="absolute top-1.5 right-1.5 opacity-0 group-hover/card:opacity-100 p-1 rounded hover:bg-red-500/10 text-red-400 transition-all"
												title="Eliminar"
											>
												<svelte:component this={iconMap.x} class="size-3" />
											</button>
										</div>
									{/each}
								</div>
							</div>
						{/each}
					</div>
				{:else if !loading && imageGroups.length === 0 && imageGroups !== undefined}
					<div class="text-center py-8 text-app-text-dim text-sm">
						Pulsa "Buscar" para encontrar imágenes similares.
					</div>
				{/if}
			</div>
		{:else}
			<div class="space-y-4">
				<button
					onclick={searchSimilarAudio}
					disabled={loading}
					class="px-6 py-2 bg-app-accent text-white rounded-lg text-sm font-semibold hover:bg-app-accent/90 disabled:opacity-40 transition-colors"
				>
					{loading ? "Buscando..." : "Buscar audio duplicado"}
				</button>

				{#if audioGroups.length > 0}
					<div class="text-sm text-app-text-dim mb-2">
						{audioGroups.length} grupo{audioGroups.length !== 1 ? "s" : ""} encontrado{audioGroups.length !== 1 ? "s" : ""}
					</div>
					<div class="space-y-3">
						{#each audioGroups as group}
							<div class="bg-app-bg border border-app-border/50 rounded-lg p-4">
								<div class="flex items-center justify-between gap-2 mb-3">
									<div class="flex items-center gap-2">
										<svelte:component this={iconMap.music} class="size-4 text-app-accent" />
										<div class="text-sm font-medium text-app-text">{group.title ?? "Sin título"}</div>
										{#if group.artist}
											<span class="text-xs text-app-text-dim">&mdash; {group.artist}</span>
										{/if}
									</div>
									{#if group.files.length > 1}
										<button
											onclick={() => deleteGroup(group.files)}
											class="text-[10px] text-red-400 hover:text-red-300 border border-red-400/20 hover:border-red-400/40 px-2 py-0.5 rounded transition-colors shrink-0"
										>
											Eliminar duplicados
										</button>
									{/if}
								</div>
								<div class="space-y-1.5">
									{#each group.files as file}
										<div class="flex items-center justify-between text-xs bg-app-surface border border-app-border/30 rounded-lg px-3 py-2 group/card cursor-pointer" onclick={() => goto(`/archive/${file.archive_id}`)} onkeydown={() => {}} role="button" tabindex="0">
											<span class="font-medium text-app-text truncate flex-1 mr-2">{file.archive_name}</span>
											<span class="text-app-text-dim shrink-0 flex items-center gap-2">
												{#if file.duration_secs}
													<span>{formatDuration(file.duration_secs)}</span>
												{/if}
												{#if file.bitrate_kbps}
													<span class="opacity-60">{file.bitrate_kbps}kbps</span>
												{/if}
												<button
													onclick={(e: MouseEvent) => { e.stopPropagation(); deleteArchive(file.archive_id, file.archive_name); }}
													class="opacity-0 group-hover/card:opacity-100 p-0.5 rounded hover:bg-red-500/10 text-red-400 transition-all"
													title="Eliminar"
												>
													<svelte:component this={iconMap.x} class="size-3" />
												</button>
											</span>
										</div>
									{/each}
								</div>
							</div>
						{/each}
					</div>
				{:else if !loading}
					<div class="text-center py-8 text-app-text-dim text-sm">
						Pulsa "Buscar audio duplicado" para encontrar canciones con mismo título y artista.
					</div>
				{/if}
			</div>
		{/if}

		{#if error}
			<p class="text-red-400 text-sm">{error}</p>
		{/if}
	</div>
</div>
