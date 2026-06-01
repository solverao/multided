<script lang="ts">
	import { invoke } from "@tauri-apps/api/core";
	import ArchiveCard, { type Archive } from "$lib/components/ArchiveCard.svelte";
	import { iconMap } from "$lib/icons";

	interface Col { id: number; context: string; name: string; description: string | null; item_count: number; created_at: string }

	let collections = $state<Col[]>([]);
	let selected = $state<Col | null>(null);
	let items = $state<Archive[]>([]);
	let loading = $state(true);
	let newName = $state("");
	let newDesc = $state("");

	async function loadCols() { try { collections = await invoke("get_collections", { context: null }); } catch (_) {} }
	async function selectCol(c: Col) { selected = c; loading = true; try { items = await invoke("get_collection_items", { collectionId: c.id }); } catch (_) {} finally { loading = false; } }
	async function create() { if (!newName.trim()) return; try { await invoke("create_collection", { context: "archivos", name: newName.trim(), description: newDesc || null }); newName = ""; newDesc = ""; await loadCols(); } catch (_) {} }
	async function del(id: number) { if (!confirm("¿Eliminar colección?")) return; try { await invoke("delete_collection", { id }); if (selected?.id === id) { selected = null; items = []; } await loadCols(); } catch (_) {} }

	$effect(() => { loadCols(); });
</script>

<div class="max-w-4xl mx-auto">
	<h1 class="text-2xl font-bold text-app-text mb-1">Colecciones</h1>
	<p class="text-app-text-dim text-sm mb-8">Agrupa archivos en colecciones temáticas.</p>

	<div class="flex gap-6">
		<div class="w-64 shrink-0 space-y-4">
			<div class="bg-app-surface border border-app-border rounded-xl p-4 space-y-3">
				<h3 class="text-[10px] font-semibold uppercase tracking-wider text-app-text-dim">Nueva colección</h3>
				<input type="text" bind:value={newName} placeholder="Nombre..." class="w-full px-3 py-1.5 bg-app-bg border border-app-border rounded-lg text-sm text-app-text focus:outline-none focus:border-app-accent" />
				<input type="text" bind:value={newDesc} placeholder="Descripción (opcional)" class="w-full px-3 py-1.5 bg-app-bg border border-app-border rounded-lg text-sm text-app-text focus:outline-none focus:border-app-accent" />
				<button onclick={create} class="w-full px-3 py-1.5 bg-app-accent text-white rounded-lg text-xs font-semibold hover:bg-app-accent/90 transition-colors">Crear</button>
			</div>

			<div class="space-y-1">
				{#each collections as c}
					<div
						onclick={() => selectCol(c)}
						onkeydown={(e: KeyboardEvent) => e.key === 'Enter' && selectCol(c)}
						role="button"
						tabindex="0"
						class="w-full flex items-center justify-between px-3 py-2 rounded-lg text-sm text-left transition-colors cursor-pointer group {selected?.id === c.id ? 'bg-app-accent/15 text-app-accent' : 'text-app-text hover:bg-app-hover'}"
					>
						<div class="flex items-center gap-2 truncate">
							<svelte:component this={iconMap.library} class="size-4 shrink-0 text-app-text-dim" />
							<span class="truncate">{c.name}</span>
						</div>
						<div class="flex items-center gap-1 shrink-0">
							<span class="text-[10px] text-app-text-dim">{c.item_count}</span>
							<button onclick={(e: MouseEvent) => { e.stopPropagation(); del(c.id); }} class="opacity-0 group-hover:opacity-100 p-0.5 rounded hover:bg-red-500/10 text-app-text-dim hover:text-red-400 transition-all"><svelte:component this={iconMap.x} class="size-3" /></button>
						</div>
					</div>
				{/each}
				{#if collections.length === 0}
					<div class="text-xs text-app-text-dim text-center py-4">Sin colecciones</div>
				{/if}
			</div>
		</div>

		<div class="flex-1 min-w-0">
			{#if selected}
				<h2 class="text-lg font-semibold text-app-text mb-1">{selected.name}</h2>
				{#if selected.description}<p class="text-xs text-app-text-dim mb-4">{selected.description}</p>{/if}
				{#if loading}
					<div class="text-app-text-dim text-sm py-4">Cargando...</div>
				{:else if items.length === 0}
					<div class="text-app-text-dim text-sm py-4">Colección vacía. Abre un archivo y usa "Añadir a colección".</div>
				{:else}
					<div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
						{#each items as archive}<ArchiveCard {archive} />{/each}
					</div>
				{/if}
			{:else}
				<div class="flex items-center justify-center h-48 text-app-text-dim text-sm">Selecciona una colección para ver su contenido</div>
			{/if}
		</div>
	</div>
</div>
