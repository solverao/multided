<script lang="ts">
	import { page } from "$app/stores";
	import { goto } from "$app/navigation";
	import { invoke } from "@tauri-apps/api/core";
	import { iconMap } from "$lib/icons";

	interface Metadata { [key: string]: any }

	interface ArchiveDetail {
		id: number;
		name: string; slug: string; type: string;
		description: string | null; author: string | null;
		version: string; status: string;
		is_public: boolean; is_featured: boolean;
		category_name: string | null; category_id: number | null;
		content_created_at: string | null; published_at: string | null;
		archived_at: string | null; created_at: string; updated_at: string;
		child_count: number | null;
		blob: { id: number; checksum: string; size: number; mime_type: string | null; extension: string | null; original_name: string | null; width: number | null; height: number | null; duration: number | null } | null;
		image_meta: Metadata | null; audio_meta: Metadata | null; video_meta: Metadata | null; model_3d_meta: Metadata | null;
	}

	let archive = $state<ArchiveDetail | null>(null);
	let thumbUrl = $state<string | null>(null);
	let loading = $state(true); let error = $state<string | null>(null);
	let deleted = $state(false); let isFav = $state(false);
	let editing = $state(false);
	let editName = $state(""); let editDesc = $state(""); let editAuthor = $state(""); let editStatus = $state(""); let editVersion = $state("");

	const typeConfig: Record<string, { bar: string; icon: string; label: string }> = {
		modelo_3d: { bar: 'bg-amber-500', icon: 'box', label: '3D' },
		video: { bar: 'bg-rose-500', icon: 'film', label: 'Video' },
		audio: { bar: 'bg-emerald-500', icon: 'music', label: 'Audio' },
		imagen: { bar: 'bg-sky-500', icon: 'image', label: 'Imagen' },
		software: { bar: 'bg-violet-500', icon: 'monitor', label: 'Software' },
		documento: { bar: 'bg-zinc-500', icon: 'file', label: 'Doc' },
	};
	let t = $derived(typeConfig[archive?.type ?? ''] ?? { bar: 'bg-zinc-500', icon: 'paperclip', label: 'Otro' });

	async function load() {
		const id = Number($page.params.id);
		if (!id) { error = "ID inválido"; loading = false; return; }
		try {
			archive = await invoke("get_archive_detail", { id });
			if (archive?.blob?.checksum) {
				try { const b64: string | null = await invoke("read_thumbnail_base64", { checksum: archive.blob.checksum }); if (b64) thumbUrl = b64; } catch (_) {}
			}
			try { isFav = await invoke("check_favorite", { archiveId: id }); } catch (_) {}
		} catch (e) { error = String(e); } finally { loading = false; }
	}

	async function toggleFav() { try { isFav = await invoke("toggle_favorite", { archiveId: archive!.id }); } catch (_) {} }

	async function del() {
		if (!archive) return;
		if (!confirm(`¿Eliminar "${archive.name}"?`)) return;
		try { await invoke("delete_archive", { id: archive.id }); deleted = true; setTimeout(() => goto("/archive"), 800); } catch (e) { error = String(e); }
	}

	function startEdit() {
		if (!archive) return;
		editName = archive.name; editDesc = archive.description ?? ""; editAuthor = archive.author ?? ""; editStatus = archive.status; editVersion = archive.version;
		editing = true;
	}

	async function saveEdit() {
		if (!archive) return;
		try {
			archive = await invoke("update_archive", { id: archive.id, input: { name: editName, description: editDesc || null, author: editAuthor || null, status: editStatus, version: editVersion } });
			editing = false;
		} catch (e) { error = String(e); }
	}

	async function changeStatus(s: string) {
		if (!archive) return;
		try { archive = await invoke("update_archive", { id: archive.id, input: { status: s } }); } catch (e) { error = String(e); }
	}

	function formatSize(bytes: number): string {
		if (!bytes) return '—';
		if (bytes < 1024) return `${bytes} B`;
		if (bytes < 1048576) return `${(bytes / 1024).toFixed(1)} KB`;
		if (bytes < 1073741824) return `${(bytes / 1048576).toFixed(1)} MB`;
		return `${(bytes / 1073741824).toFixed(2)} GB`;
	}

	function formatDate(date: string | null): string { if (!date) return '—'; return date.slice(0, 10).split('-').reverse().join('/'); }
	function formatDuration(secs: number | null): string { if (!secs) return '—'; const m = Math.floor(secs / 60); const s = Math.floor(secs % 60); return `${m}:${s.toString().padStart(2, "0")}`; }

	const statuses: Record<string, string> = { draft: 'Borrador', published: 'Publicado', archived: 'Archivado' };
	$effect(() => { load(); });
</script>

{#if loading}
	<div class="text-app-text-dim text-sm py-8">Cargando...</div>
{:else if deleted}
	<div class="text-sm text-emerald-400 py-8">Archivo eliminado. Redirigiendo...</div>
{:else if error}
	<div class="text-red-400 text-sm py-8">{error}</div>
	<a href="/archive" class="text-app-accent text-sm hover:underline">Volver al listado</a>
{:else if archive}
	<div class="max-w-3xl mx-auto">
		<a href="/archive" class="inline-flex items-center gap-1 text-xs text-app-text-dim hover:text-app-text mb-4 transition-colors">
			<svelte:component this={iconMap['chevron-left']} class="size-3" /> Listado
		</a>

		<div class="bg-app-surface border border-app-border rounded-xl overflow-hidden">
			<div class="h-1.5 {t.bar}"></div>

			{#if thumbUrl}
				<div class="h-56 bg-app-bg flex items-center justify-center overflow-hidden border-b border-app-border">
					<img src={thumbUrl} alt={archive.name} class="w-full h-full object-cover" />
				</div>
			{/if}

			<div class="p-6 space-y-6">
				<div class="flex items-start justify-between gap-4">
					<div class="flex-1">
						{#if editing}
							<div class="space-y-2 mb-3">
								<input bind:value={editName} class="w-full px-3 py-1.5 bg-app-bg border border-app-border rounded-lg text-sm font-bold text-app-text focus:outline-none focus:border-app-accent" />
								<input bind:value={editDesc} placeholder="Descripción" class="w-full px-3 py-1.5 bg-app-bg border border-app-border rounded-lg text-sm text-app-text focus:outline-none focus:border-app-accent" />
								<input bind:value={editAuthor} placeholder="Autor" class="w-full px-3 py-1.5 bg-app-bg border border-app-border rounded-lg text-sm text-app-text focus:outline-none focus:border-app-accent" />
								<div class="flex gap-2">
									<select bind:value={editStatus} class="px-3 py-1.5 bg-app-bg border border-app-border rounded-lg text-sm text-app-text">
										<option value="draft">Borrador</option>
										<option value="published">Publicado</option>
										<option value="archived">Archivado</option>
									</select>
									<input bind:value={editVersion} placeholder="Versión" class="w-24 px-3 py-1.5 bg-app-bg border border-app-border rounded-lg text-sm text-app-text focus:outline-none focus:border-app-accent" />
								</div>
								<div class="flex gap-2">
									<button onclick={saveEdit} class="px-4 py-1.5 bg-app-accent text-white rounded-lg text-xs font-semibold hover:bg-app-accent/90">Guardar</button>
									<button onclick={() => editing = false} class="px-4 py-1.5 bg-app-bg border border-app-border text-app-text rounded-lg text-xs hover:bg-app-hover">Cancelar</button>
								</div>
							</div>
						{:else}
							<div class="flex items-center gap-2 mb-1">
								<h1 class="text-xl font-bold text-app-text">{archive.name}</h1>
								<span class="px-2 py-0.5 rounded-full text-[10px] font-semibold uppercase {archive.status === 'published' ? 'bg-emerald-500/10 text-emerald-400' : archive.status === 'draft' ? 'bg-amber-500/10 text-amber-400' : 'bg-zinc-500/10 text-zinc-400'}">
									{statuses[archive.status] ?? archive.status}
								</span>
							</div>
							<div class="flex items-center gap-3 text-xs text-app-text-dim">
								<span class="flex items-center gap-1"><svelte:component this={iconMap[t.icon]} class="size-3.5" />{t.label}</span>
								{#if archive.category_name}<span>&middot; {archive.category_name}</span>{/if}
								<span>&middot; v{archive.version}</span>
							</div>
						{/if}
					</div>

					<div class="flex items-center gap-1.5 shrink-0">
						<button onclick={toggleFav} class="p-1.5 rounded-lg transition-colors {isFav ? 'text-amber-400 bg-amber-500/10' : 'text-app-text-dim hover:text-amber-400 hover:bg-app-hover'}" title="Favorito">
							<svelte:component this={iconMap.star} class="size-4" fill={isFav ? 'currentColor' : 'none'} />
						</button>
						<button onclick={startEdit} class="px-3 py-1.5 text-xs font-medium text-app-text-dim hover:text-app-text border border-app-border/40 hover:border-app-border rounded-lg transition-colors">Editar</button>
						<button onclick={del} class="px-3 py-1.5 text-xs font-medium text-red-400 hover:text-red-300 border border-red-400/20 hover:border-red-400/40 rounded-lg transition-colors">Eliminar</button>
					</div>
				</div>

				{#if !editing}
					{#if archive.description}<p class="text-sm text-app-text-dim leading-relaxed">{archive.description}</p>{/if}
					{#if archive.author}<div class="text-sm"><span class="text-app-text-dim">Autor: </span><span class="text-app-text">{archive.author}</span></div>{/if}

					<div class="flex gap-2 text-[10px]">
						<button onclick={() => changeStatus("draft")} class="px-2 py-1 rounded border {archive.status === 'draft' ? 'border-amber-400/40 text-amber-400 bg-amber-500/10' : 'border-app-border text-app-text-dim hover:text-app-text'}">Borrador</button>
						<button onclick={() => changeStatus("published")} class="px-2 py-1 rounded border {archive.status === 'published' ? 'border-emerald-400/40 text-emerald-400 bg-emerald-500/10' : 'border-app-border text-app-text-dim hover:text-app-text'}">Publicado</button>
						<button onclick={() => changeStatus("archived")} class="px-2 py-1 rounded border {archive.status === 'archived' ? 'border-zinc-400/40 text-zinc-400 bg-zinc-500/10' : 'border-app-border text-app-text-dim hover:text-app-text'}">Archivado</button>
					</div>
				{/if}

				{#if archive.blob}
					<div class="bg-app-bg border border-app-border/50 rounded-lg p-4 space-y-2">
						<h3 class="text-xs font-semibold uppercase tracking-wider text-app-text-dim mb-2">Archivo</h3>
						<div class="grid grid-cols-2 sm:grid-cols-4 gap-x-6 gap-y-2 text-sm">
							<div><span class="text-app-text-dim">Nombre:</span> <span class="text-app-text">{archive.blob.original_name ?? '—'}</span></div>
							<div><span class="text-app-text-dim">Tamaño:</span> <span class="text-app-text">{formatSize(archive.blob.size)}</span></div>
							<div><span class="text-app-text-dim">Tipo:</span> <span class="text-app-text">{archive.blob.mime_type ?? '—'}</span></div>
							<div><span class="text-app-text-dim">Extensión:</span> <span class="text-app-text">{archive.blob.extension ?? '—'}</span></div>
							<div class="col-span-2"><span class="text-app-text-dim">SHA-256:</span> <span class="text-app-text font-mono text-xs break-all">{archive.blob.checksum}</span></div>
							{#if archive.blob.width && archive.blob.height}<div><span class="text-app-text-dim">Dimensiones:</span> <span class="text-app-text">{archive.blob.width}x{archive.blob.height}px</span></div>{/if}
							{#if archive.blob.duration}<div><span class="text-app-text-dim">Duración:</span> <span class="text-app-text">{formatDuration(archive.blob.duration)}</span></div>{/if}
						</div>
					</div>
				{/if}

				{#if archive.image_meta}
					<div class="bg-app-bg border border-app-border/50 rounded-lg p-4 space-y-2">
						<h3 class="text-xs font-semibold uppercase tracking-wider text-sky-400 mb-2">Metadatos de imagen</h3>
						<div class="grid grid-cols-2 sm:grid-cols-4 gap-x-6 gap-y-2 text-sm">
							{#if archive.image_meta.width}<div><span class="text-app-text-dim">Ancho:</span> <span class="text-app-text">{archive.image_meta.width}px</span></div>{/if}
							{#if archive.image_meta.height}<div><span class="text-app-text-dim">Alto:</span> <span class="text-app-text">{archive.image_meta.height}px</span></div>{/if}
							{#if archive.image_meta.exif_make}<div><span class="text-app-text-dim">Cámara:</span> <span class="text-app-text">{archive.image_meta.exif_make}</span></div>{/if}
							{#if archive.image_meta.exif_model}<div><span class="text-app-text-dim">Modelo:</span> <span class="text-app-text">{archive.image_meta.exif_model}</span></div>{/if}
							{#if archive.image_meta.exif_iso}<div><span class="text-app-text-dim">ISO:</span> <span class="text-app-text">{archive.image_meta.exif_iso}</span></div>{/if}
							{#if archive.image_meta.exif_aperture}<div><span class="text-app-text-dim">Apertura:</span> <span class="text-app-text">f/{archive.image_meta.exif_aperture?.toFixed(1)}</span></div>{/if}
							{#if archive.image_meta.exif_shutter}<div><span class="text-app-text-dim">Obturador:</span> <span class="text-app-text">{archive.image_meta.exif_shutter}</span></div>{/if}
							{#if archive.image_meta.exif_focal}<div><span class="text-app-text-dim">Focal:</span> <span class="text-app-text">{archive.image_meta.exif_focal?.toFixed(0)}mm</span></div>{/if}
							{#if archive.image_meta.color_space}<div><span class="text-app-text-dim">Espacio color:</span> <span class="text-app-text">{archive.image_meta.color_space}</span></div>{/if}
							{#if archive.image_meta.phash}<div class="col-span-2"><span class="text-app-text-dim">dHash:</span> <span class="text-app-text font-mono text-xs">{archive.image_meta.phash}</span></div>{/if}
						</div>
					</div>
				{/if}

				{#if archive.audio_meta}
					<div class="bg-app-bg border border-app-border/50 rounded-lg p-4 space-y-2">
						<h3 class="text-xs font-semibold uppercase tracking-wider text-emerald-400 mb-2">Metadatos de audio</h3>
						<div class="grid grid-cols-2 sm:grid-cols-4 gap-x-6 gap-y-2 text-sm">
							{#if archive.audio_meta.title}<div><span class="text-app-text-dim">Título:</span> <span class="text-app-text">{archive.audio_meta.title}</span></div>{/if}
							{#if archive.audio_meta.artist}<div><span class="text-app-text-dim">Artista:</span> <span class="text-app-text">{archive.audio_meta.artist}</span></div>{/if}
							{#if archive.audio_meta.album}<div><span class="text-app-text-dim">Álbum:</span> <span class="text-app-text">{archive.audio_meta.album}</span></div>{/if}
							{#if archive.audio_meta.duration_secs}<div><span class="text-app-text-dim">Duración:</span> <span class="text-app-text">{formatDuration(archive.audio_meta.duration_secs)}</span></div>{/if}
							{#if archive.audio_meta.bitrate_kbps}<div><span class="text-app-text-dim">Bitrate:</span> <span class="text-app-text">{archive.audio_meta.bitrate_kbps} kbps</span></div>{/if}
							{#if archive.audio_meta.sample_rate}<div><span class="text-app-text-dim">Sample rate:</span> <span class="text-app-text">{archive.audio_meta.sample_rate} Hz</span></div>{/if}
							{#if archive.audio_meta.channels}<div><span class="text-app-text-dim">Canales:</span> <span class="text-app-text">{archive.audio_meta.channels === 1 ? 'Mono' : archive.audio_meta.channels === 2 ? 'Stereo' : archive.audio_meta.channels}</span></div>{/if}
							{#if archive.audio_meta.codec}<div><span class="text-app-text-dim">Códec:</span> <span class="text-app-text">{archive.audio_meta.codec}</span></div>{/if}
						</div>
					</div>
				{/if}

				{#if archive.video_meta}
					<div class="bg-app-bg border border-app-border/50 rounded-lg p-4 space-y-2">
						<h3 class="text-xs font-semibold uppercase tracking-wider text-rose-400 mb-2">Metadatos de video</h3>
						<div class="grid grid-cols-2 sm:grid-cols-4 gap-x-6 gap-y-2 text-sm">
							{#if archive.video_meta.width && archive.video_meta.height}<div><span class="text-app-text-dim">Resolución:</span> <span class="text-app-text">{archive.video_meta.width}x{archive.video_meta.height}</span></div>{/if}
							{#if archive.video_meta.duration_secs}<div><span class="text-app-text-dim">Duración:</span> <span class="text-app-text">{formatDuration(archive.video_meta.duration_secs)}</span></div>{/if}
							{#if archive.video_meta.fps}<div><span class="text-app-text-dim">FPS:</span> <span class="text-app-text">{archive.video_meta.fps?.toFixed(1)}</span></div>{/if}
							{#if archive.video_meta.codec_video}<div><span class="text-app-text-dim">Códec video:</span> <span class="text-app-text">{archive.video_meta.codec_video}</span></div>{/if}
							{#if archive.video_meta.codec_audio}<div><span class="text-app-text-dim">Códec audio:</span> <span class="text-app-text">{archive.video_meta.codec_audio}</span></div>{/if}
						</div>
					</div>
				{/if}

				{#if archive.model_3d_meta}
					<div class="bg-app-bg border border-app-border/50 rounded-lg p-4 space-y-2">
						<h3 class="text-xs font-semibold uppercase tracking-wider text-amber-400 mb-2">Metadatos 3D</h3>
						<div class="grid grid-cols-2 sm:grid-cols-4 gap-x-6 gap-y-2 text-sm">
							{#if archive.model_3d_meta.triangles}<div><span class="text-app-text-dim">Triángulos:</span> <span class="text-app-text">{archive.model_3d_meta.triangles?.toLocaleString()}</span></div>{/if}
							{#if archive.model_3d_meta.vertices}<div><span class="text-app-text-dim">Vértices:</span> <span class="text-app-text">{archive.model_3d_meta.vertices?.toLocaleString()}</span></div>{/if}
							{#if archive.model_3d_meta.width_mm}<div><span class="text-app-text-dim">Ancho:</span> <span class="text-app-text">{archive.model_3d_meta.width_mm?.toFixed(1)}mm</span></div>{/if}
							{#if archive.model_3d_meta.height_mm}<div><span class="text-app-text-dim">Alto:</span> <span class="text-app-text">{archive.model_3d_meta.height_mm?.toFixed(1)}mm</span></div>{/if}
							{#if archive.model_3d_meta.depth_mm}<div><span class="text-app-text-dim">Profundidad:</span> <span class="text-app-text">{archive.model_3d_meta.depth_mm?.toFixed(1)}mm</span></div>{/if}
							{#if archive.model_3d_meta.surface_area_mm2}<div><span class="text-app-text-dim">Superficie:</span> <span class="text-app-text">{archive.model_3d_meta.surface_area_mm2?.toFixed(1)}mm²</span></div>{/if}
							{#if archive.model_3d_meta.volume_mm3}<div><span class="text-app-text-dim">Volumen:</span> <span class="text-app-text">{archive.model_3d_meta.volume_mm3?.toFixed(1)}mm³</span></div>{/if}
						</div>
					</div>
				{/if}

				<div class="text-xs text-app-text-dim flex flex-wrap gap-x-4 gap-y-1 pt-2 border-t border-app-border/30">
					<span>Creado: {formatDate(archive.created_at)}</span>
					<span>Actualizado: {formatDate(archive.updated_at)}</span>
					{#if archive.published_at}<span>Publicado: {formatDate(archive.published_at)}</span>{/if}
					{#if archive.content_created_at}<span>Contenido: {formatDate(archive.content_created_at)}</span>{/if}
				</div>
			</div>
		</div>
	</div>
{/if}
