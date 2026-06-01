<script lang="ts">
	import { invoke } from "@tauri-apps/api/core";
	import ArchiveCard, { type Archive } from "$lib/components/ArchiveCard.svelte";
	import { iconMap } from "$lib/icons";

	let items = $state<Archive[]>([]);
	let loading = $state(true);

	async function load() {
		loading = true;
		try { items = await invoke("get_favorites"); } catch (_) {} finally { loading = false; }
	}

	$effect(() => { load(); });
</script>

<div class="max-w-4xl mx-auto">
	<h1 class="text-2xl font-bold text-app-text mb-6">Favoritos</h1>

	{#if loading}
		<div class="text-app-text-dim text-sm py-8">Cargando...</div>
	{:else if items.length === 0}
		<div class="text-center py-16">
			<svelte:component this={iconMap.star} class="size-12 text-app-text-dim mx-auto mb-4 opacity-40" />
			<p class="text-app-text-dim text-sm">No hay favoritos todavía</p>
			<p class="text-app-text-dim text-xs mt-1">Marca archivos como favoritos desde la vista de detalle</p>
		</div>
	{:else}
		<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
			{#each items as archive}
				<ArchiveCard {archive} />
			{/each}
		</div>
	{/if}
</div>
