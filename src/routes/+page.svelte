<script lang="ts">
	import { invoke } from "@tauri-apps/api/core";
	import { iconMap } from "$lib/icons";
	import { onMount } from "svelte";

	interface Stats { total_archives: number; total_size: number; total_blobs: number; by_type: { type: string; count: number; size: number }[]; favorites: number; tags: number; collections: number; recent_count: number }
	let stats = $state<Stats | null>(null);
	let loading = $state(true);

	const typeLabels: Record<string, { icon: string; label: string; color: string }> = {
		modelo_3d: { icon: 'box', label: '3D', color: 'text-amber-400' },
		video: { icon: 'film', label: 'Video', color: 'text-rose-400' },
		audio: { icon: 'music', label: 'Audio', color: 'text-emerald-400' },
		imagen: { icon: 'image', label: 'Imagen', color: 'text-sky-400' },
		software: { icon: 'monitor', label: 'Software', color: 'text-violet-400' },
		documento: { icon: 'file', label: 'Documento', color: 'text-zinc-400' },
		otro: { icon: 'paperclip', label: 'Otro', color: 'text-zinc-400' },
	};

	function fmt(bytes: number): string {
		if (!bytes) return '0 B';
		if (bytes < 1024) return bytes + ' B';
		if (bytes < 1048576) return (bytes/1024).toFixed(1) + ' KB';
		if (bytes < 1073741824) return (bytes/1048576).toFixed(1) + ' MB';
		return (bytes/1073741824).toFixed(2) + ' GB';
	}

	onMount(async () => { try { stats = await invoke("get_stats"); } catch (_) {} finally { loading = false; } });
</script>

<div class="max-w-4xl mx-auto">
	<h1 class="text-2xl font-bold text-app-text mb-1">Bienvenido a multided</h1>
	<p class="text-app-text-dim text-sm mb-8">Gestor de activos digitales con indexado, metadatos, deduplicación y thumbnails.</p>

	{#if loading}
		<div class="text-app-text-dim text-sm py-8">Cargando estadísticas...</div>
	{:else if stats}
		<div class="grid grid-cols-2 sm:grid-cols-4 gap-3 mb-8">
			<div class="bg-app-surface border border-app-border rounded-xl p-4 text-center">
				<div class="text-2xl font-bold text-app-accent">{stats.total_archives}</div>
				<div class="text-[10px] uppercase tracking-wider text-app-text-dim mt-1">Archivos</div>
			</div>
			<div class="bg-app-surface border border-app-border rounded-xl p-4 text-center">
				<div class="text-2xl font-bold text-app-accent">{stats.total_blobs}</div>
				<div class="text-[10px] uppercase tracking-wider text-app-text-dim mt-1">Blobs únicos</div>
			</div>
			<div class="bg-app-surface border border-app-border rounded-xl p-4 text-center">
				<div class="text-2xl font-bold text-app-accent">{fmt(stats.total_size)}</div>
				<div class="text-[10px] uppercase tracking-wider text-app-text-dim mt-1">Almacenamiento</div>
			</div>
			<div class="bg-app-surface border border-app-border rounded-xl p-4 text-center">
				<div class="text-2xl font-bold text-emerald-400">{stats.recent_count}</div>
				<div class="text-[10px] uppercase tracking-wider text-app-text-dim mt-1">Últimos 7 días</div>
			</div>
		</div>

		<div class="grid grid-cols-1 sm:grid-cols-2 gap-6 mb-6">
			<div class="bg-app-surface border border-app-border rounded-xl p-5">
				<h3 class="text-xs font-semibold uppercase tracking-wider text-app-text-dim mb-3">Por tipo</h3>
				<div class="space-y-2">
					{#each stats.by_type as t}
						{@const cfg = typeLabels[t.type] ?? typeLabels.otro}
						<div class="flex items-center gap-3">
							<div class="flex-1">
								<div class="flex justify-between text-sm mb-0.5">
									<span class="flex items-center gap-1.5 text-app-text">
										<svelte:component this={iconMap[cfg.icon]} class="size-3.5 {cfg.color}" />
										{cfg.label}
									</span>
									<span class="text-app-text-dim">{t.count}</span>
								</div>
								<div class="w-full h-1.5 bg-app-bg rounded-full overflow-hidden">
									<div class="h-full {cfg.color.replace('text-', 'bg-')}/30 rounded-full" style="width: {Math.min(100, (t.count / stats.total_archives) * 100)}%"></div>
								</div>
							</div>
							<span class="text-[10px] text-app-text-dim w-14 text-right">{fmt(t.size)}</span>
						</div>
					{/each}
				</div>
			</div>

			<div class="bg-app-surface border border-app-border rounded-xl p-5">
				<h3 class="text-xs font-semibold uppercase tracking-wider text-app-text-dim mb-3">Acceso rápido</h3>
				<div class="grid grid-cols-2 gap-2">
					<a href="/archive" class="flex items-center gap-3 p-3 rounded-lg border border-app-border/50 hover:bg-app-hover transition-colors">
						<span class="w-9 h-9 rounded-lg bg-app-accent/10 flex items-center justify-center"><svelte:component this={iconMap.list} class="size-4.5 text-app-accent" /></span>
						<div><div class="text-sm font-medium text-app-text">Archivos</div><div class="text-[10px] text-app-text-dim">Listado completo</div></div>
					</a>
					<a href="/archive/favorites" class="flex items-center gap-3 p-3 rounded-lg border border-app-border/50 hover:bg-app-hover transition-colors">
						<span class="w-9 h-9 rounded-lg bg-amber-500/10 flex items-center justify-center"><svelte:component this={iconMap.star} class="size-4.5 text-amber-400" /></span>
						<div><div class="text-sm font-medium text-app-text">Favoritos</div><div class="text-[10px] text-app-text-dim">{stats.favorites} items</div></div>
					</a>
					<a href="/archive/tags" class="flex items-center gap-3 p-3 rounded-lg border border-app-border/50 hover:bg-app-hover transition-colors">
						<span class="w-9 h-9 rounded-lg bg-sky-500/10 flex items-center justify-center"><svelte:component this={iconMap.tag} class="size-4.5 text-sky-400" /></span>
						<div><div class="text-sm font-medium text-app-text">Tags</div><div class="text-[10px] text-app-text-dim">{stats.tags} etiquetas</div></div>
					</a>
					<a href="/archive/collections" class="flex items-center gap-3 p-3 rounded-lg border border-app-border/50 hover:bg-app-hover transition-colors">
						<span class="w-9 h-9 rounded-lg bg-emerald-500/10 flex items-center justify-center"><svelte:component this={iconMap.library} class="size-4.5 text-emerald-400" /></span>
						<div><div class="text-sm font-medium text-app-text">Colecciones</div><div class="text-[10px] text-app-text-dim">{stats.collections} colecciones</div></div>
					</a>
					<a href="/scan" class="flex items-center gap-3 p-3 rounded-lg border border-app-border/50 hover:bg-app-hover transition-colors">
						<span class="w-9 h-9 rounded-lg bg-violet-500/10 flex items-center justify-center"><svelte:component this={iconMap.search} class="size-4.5 text-violet-400" /></span>
						<div><div class="text-sm font-medium text-app-text">Escanear</div><div class="text-[10px] text-app-text-dim">Indexar directorio</div></div>
					</a>
					<a href="/duplicates" class="flex items-center gap-3 p-3 rounded-lg border border-app-border/50 hover:bg-app-hover transition-colors">
						<span class="w-9 h-9 rounded-lg bg-rose-500/10 flex items-center justify-center"><svelte:component this={iconMap['git-compare']} class="size-4.5 text-rose-400" /></span>
						<div><div class="text-sm font-medium text-app-text">Duplicados</div><div class="text-[10px] text-app-text-dim">Similitudes</div></div>
					</a>
				</div>
			</div>
		</div>
	{/if}
</div>
