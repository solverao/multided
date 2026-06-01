<script lang="ts">
	export interface Archive {
		id: number;
		user_id: number;
		user_name: string | null;
		category_id: number | null;
		category_name: string | null;
		parent_id: number | null;
		archive_blob_id: number | null;
		blob: {
			id: number;
			checksum: string;
			partial_checksum: string | null;
			size: number;
			disk: string;
			path: string;
			mime_type: string | null;
			extension: string | null;
			original_name: string | null;
			width: number | null;
			height: number | null;
			duration: number | null;
		} | null;
		type: string;
		slug: string;
		name: string;
		description: string | null;
		meta_data: string | null;
		author: string | null;
		content_created_at: string | null;
		version: string;
		is_public: boolean;
		is_featured: boolean;
		status: string;
		views_count: number;
		downloads_count: number;
		likes_count: number;
		published_at: string | null;
		archived_at: string | null;
		created_at: string;
		updated_at: string;
		child_count: number | null;
	}

	import { iconMap } from "$lib/icons";
	import { invoke } from "@tauri-apps/api/core";
	import { goto } from "$app/navigation";
	import { onMount } from "svelte";

	interface Props {
		archive: Archive;
	}

	let { archive }: Props = $props();

	const typeConfig: Record<string, { bar: string; icon: string; label: string }> = {
		modelo_3d: { bar: 'bg-amber-500', icon: 'box', label: '3D' },
		video: { bar: 'bg-rose-500', icon: 'film', label: 'Video' },
		audio: { bar: 'bg-emerald-500', icon: 'music', label: 'Audio' },
		imagen: { bar: 'bg-sky-500', icon: 'image', label: 'Imagen' },
		software: { bar: 'bg-violet-500', icon: 'monitor', label: 'Software' },
		documento: { bar: 'bg-zinc-500', icon: 'file', label: 'Doc' },
	};
	const t = $derived(typeConfig[archive.type] ?? { bar: 'bg-zinc-500', icon: 'paperclip', label: 'Otro' });

	let thumbPath = $state<string | null>(null);

	async function loadThumb() {
		if (!archive.blob?.checksum) return;
		try {
			const b64: string | null = await invoke("read_thumbnail_base64", {
				checksum: archive.blob.checksum,
			});
			if (b64) {
				thumbPath = b64;
			}
		} catch (_) {}
	}

	onMount(() => {
		loadThumb();
	});

	const statusBadge: Record<string, string> = {
		draft: 'bg-amber-500/10 text-amber-400',
		published: 'bg-emerald-500/10 text-emerald-400',
		archived: 'bg-zinc-500/10 text-zinc-400',
	};
	const sb = $derived(statusBadge[archive.status] ?? 'bg-zinc-500/10 text-zinc-400');

	const statusLabel: Record<string, string> = {
		draft: 'Borrador',
		published: 'Publicado',
		archived: 'Archivado',
	};
	const sl = $derived(statusLabel[archive.status] ?? archive.status);

	function formatSize(bytes: number): string {
		if (!bytes) return '—';
		if (bytes < 1024) return `${bytes} B`;
		if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
		if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
		return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
	}

	function formatDate(date: string): string {
		if (!date) return '';
		return date.slice(0, 10).split('-').reverse().join('/');
	}
</script>

<div
	onclick={() => goto(`/archive/${archive.id}`)}
	onkeydown={(e) => e.key === 'Enter' && goto(`/archive/${archive.id}`)}
	role="button"
	tabindex="0"
	class="group relative rounded-lg {archive.parent_id ? 'bg-app-surface/50 border-app-border/30' : 'bg-app-surface/50 border-app-border/50'} border overflow-hidden hover:border-app-border-strong hover:bg-app-hover/70 cursor-pointer transition-all duration-200"
>
	<div class="h-1.5 {archive.parent_id ? 'bg-app-text-dim' : t.bar}"></div>

	{#if thumbPath}
		<div class="h-24 bg-app-bg flex items-center justify-center overflow-hidden">
			<img src={thumbPath} alt={archive.name} class="w-full h-full object-cover" loading="lazy" />
		</div>
	{/if}

	<div class="p-4">
		<div class="flex items-start justify-between mb-3">
			<span class="text-3xl">
				<svelte:component this={iconMap[archive.parent_id ? 'file' : t.icon]} class="size-7" />
			</span>
			<span class="px-2 py-0.5 rounded-full text-[10px] font-semibold uppercase tracking-wider {sb}">
				{sl}
			</span>
		</div>

		<h3 class="font-medium text-sm text-app-text truncate mb-1">{archive.name}</h3>
		{#if archive.category_name}
			<p class="text-xs text-app-text-dim truncate mb-2">{archive.category_name}</p>
		{/if}

		{#if archive.child_count != null && archive.child_count > 0}
			<div class="mb-2">
				<span class="inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-[10px] font-medium bg-app-accent/10 text-app-accent">
					<svelte:component this={iconMap.box} class="size-3" />
					{archive.child_count} archivo{archive.child_count !== 1 ? 's' : ''}
				</span>
			</div>
		{/if}

		{#if archive.parent_id}
			<div class="text-[10px] text-app-text-dim mb-1">
				Parte de un grupo
			</div>
		{/if}

		<div class="flex items-center gap-3 text-[11px] text-app-text-dim">
			{#if archive.blob?.size}
				<span>{formatSize(archive.blob.size)}</span>
			{/if}
			<span>{formatDate(archive.created_at)}</span>
		</div>
	</div>
</div>
