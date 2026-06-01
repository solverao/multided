<script lang="ts">
	import { invoke } from "@tauri-apps/api/core";
	import ArchiveCard, { type Archive } from "$lib/components/ArchiveCard.svelte";
	import { iconMap } from "$lib/icons";

	interface TagWithCount { id: number; context: string; name: string; color: string | null; count: number }

	let tags = $state<TagWithCount[]>([]);
	let selectedTag = $state<TagWithCount | null>(null);
	let items = $state<Archive[]>([]);
	let loading = $state(true);
	let newName = $state("");
	let newColor = $state("");

	async function loadTags() { try { tags = await invoke("get_tags", { context: null }); } catch (_) {} }
	async function selectTag(t: TagWithCount) { selectedTag = t; loading = true; try { items = await invoke("get_archives_by_tag", { tagId: t.id }); } catch (_) {} finally { loading = false; } }
	async function create() { if (!newName.trim()) return; try { await invoke("create_tag", { context: "archivos", name: newName.trim(), color: newColor || null }); newName = ""; newColor = ""; await loadTags(); } catch (_) {} }
	async function del(id: number) { if (!confirm("¿Eliminar tag?")) return; try { await invoke("delete_tag", { id }); if (selectedTag?.id === id) { selectedTag = null; items = []; } await loadTags(); } catch (_) {} }

	$effect(() => { loadTags(); });
</script>

<div class="max-w-4xl mx-auto">
	<h1 class="text-2xl font-bold text-app-text mb-1">Tags</h1>
	<p class="text-app-text-dim text-sm mb-8">Etiquetas para organizar archivos por contexto.</p>

	<div class="flex gap-6">
		<div class="w-64 shrink-0 space-y-4">
			<div class="bg-app-surface border border-app-border rounded-xl p-4 space-y-3">
				<h3 class="text-[10px] font-semibold uppercase tracking-wider text-app-text-dim">Nuevo tag</h3>
				<input type="text" bind:value={newName} placeholder="Nombre..." class="w-full px-3 py-1.5 bg-app-bg border border-app-border rounded-lg text-sm text-app-text focus:outline-none focus:border-app-accent" />
				<div class="flex gap-2">
					<input type="text" bind:value={newColor} placeholder="Color (ej: #ff5500)" class="flex-1 px-3 py-1.5 bg-app-bg border border-app-border rounded-lg text-sm text-app-text focus:outline-none focus:border-app-accent" />
					<button onclick={create} class="px-3 py-1.5 bg-app-accent text-white rounded-lg text-xs font-semibold hover:bg-app-accent/90 transition-colors">+</button>
				</div>
			</div>

			<div class="space-y-1">
				{#each tags as t}
					<div
						onclick={() => selectTag(t)}
						onkeydown={(e: KeyboardEvent) => e.key === 'Enter' && selectTag(t)}
						role="button"
						tabindex="0"
						class="w-full flex items-center justify-between px-3 py-2 rounded-lg text-sm text-left transition-colors cursor-pointer {selectedTag?.id === t.id ? 'bg-app-accent/15 text-app-accent' : 'text-app-text hover:bg-app-hover'}"
					>
						<div class="flex items-center gap-2 truncate">
							<span class="w-2.5 h-2.5 rounded-full shrink-0" style="background: {t.color ?? '#666'}"></span>
							<span class="truncate">{t.name}</span>
						</div>
						<div class="flex items-center gap-1 shrink-0">
							<span class="text-[10px] text-app-text-dim">{t.count}</span>
							<button onclick={(e: MouseEvent) => { e.stopPropagation(); del(t.id); }} class="p-0.5 rounded hover:bg-red-500/10 text-app-text-dim hover:text-red-400 transition-colors"><svelte:component this={iconMap.x} class="size-3" /></button>
						</div>
					</div>
				{/each}
				{#if tags.length === 0}
					<div class="text-xs text-app-text-dim text-center py-4">Sin tags</div>
				{/if}
			</div>
		</div>

		<div class="flex-1 min-w-0">
			{#if selectedTag}
				<h2 class="text-lg font-semibold text-app-text mb-4 flex items-center gap-2">
					<span class="w-3 h-3 rounded-full shrink-0" style="background: {selectedTag.color ?? '#666'}"></span>
					{selectedTag.name}
				</h2>
				{#if loading}
					<div class="text-app-text-dim text-sm py-4">Cargando...</div>
				{:else if items.length === 0}
					<div class="text-app-text-dim text-sm py-4">Sin archivos con este tag</div>
				{:else}
					<div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
						{#each items as archive}<ArchiveCard {archive} />{/each}
					</div>
				{/if}
			{:else}
				<div class="flex items-center justify-center h-48 text-app-text-dim text-sm">Selecciona un tag para ver sus archivos</div>
			{/if}
		</div>
	</div>
</div>
