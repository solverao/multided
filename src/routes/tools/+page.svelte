<script lang="ts">
	import { invoke } from "@tauri-apps/api/core";
	import { goto } from "$app/navigation";
	import ArchiveCard, { type Archive } from "$lib/components/ArchiveCard.svelte";
	import { iconMap } from "$lib/icons";

	interface PaginatedResult {
		items: Archive[];
		total: number;
		page: number;
		per_page: number;
	}

	let items = $state<Archive[]>([]);
	let total = $state(0);
	let page = $state(1);
	let totalPages = $state(0);
	let statusFilter = $state("");
	let includeChildren = $state(false);
	let loading = $state(true);
	let perPage = 12;

	const filterOptions = [
		{ label: "Todos", value: "" },
		{ label: "Borrador", value: "draft" },
		{ label: "Publicado", value: "published" },
		{ label: "Archivado", value: "archived" },
	];

	async function fetchArchives() {
		loading = true;
		try {
			const result: PaginatedResult = await invoke("get_archives", {
				status: statusFilter || null,
				page,
				perPage,
				includeChildren,
			});
			items = result.items;
			total = result.total;
			totalPages = Math.ceil(result.total / perPage);
		} catch (e) {
			console.error("Error fetching tools:", e);
			items = [];
		}
		loading = false;
	}

	$effect(() => {
		page;
		statusFilter;
		includeChildren;
		fetchArchives();
	});

	function setFilter(value: string) {
		statusFilter = value;
		page = 1;
	}

	function prevPage() {
		if (page > 1) page--;
	}

	function nextPage() {
		if (page < totalPages) page++;
	}
</script>

<div class="space-y-6">
	<div class="flex items-center justify-between">
		<h1 class="text-3xl font-bold text-neutral-200">Listado</h1>
		<button
			onclick={() => goto("/tools/new")}
			class="px-4 py-2 rounded-lg text-sm font-medium bg-amber-500 hover:bg-amber-400 text-neutral-950 cursor-pointer transition-colors inline-flex items-center gap-1.5"
		>
			<svelte:component this={iconMap.plus} class="size-4" />
			Cargar nuevo
		</button>
	</div>

	<div class="flex gap-2 flex-wrap">
		{#each filterOptions as opt}
			<button
				onclick={() => setFilter(opt.value)}
				class="px-3 py-1.5 rounded-lg text-xs font-medium transition-all cursor-pointer
					{statusFilter === opt.value
						? 'bg-amber-500 text-neutral-950'
						: 'bg-neutral-900 text-neutral-400 hover:bg-neutral-800 hover:text-neutral-200'}"
			>
				{opt.label}
			</button>
		{/each}
	</div>

	<div class="flex items-center gap-3">
		<button
			type="button"
			onclick={() => includeChildren = !includeChildren}
			class="relative inline-flex h-5 w-9 items-center rounded-full transition-colors cursor-pointer {includeChildren ? 'bg-amber-500' : 'bg-neutral-700'}"
			role="switch"
			aria-checked={includeChildren}
			aria-label="Mostrar contenido"
		>
			<span class="inline-block h-3.5 w-3.5 transform rounded-full bg-white transition-transform {includeChildren ? 'translate-x-4.5' : 'translate-x-0.5'}"></span>
		</button>
		<span class="text-xs text-neutral-400">Mostrar contenido</span>
	</div>

	{#if loading}
		<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4">
			{#each Array(8) as _}
				<div class="h-44 rounded-lg bg-neutral-900/30 animate-pulse"></div>
			{/each}
		</div>
	{:else if items.length === 0}
		<div class="flex flex-col items-center justify-center py-24 text-neutral-500">
			<span class="mb-4">
				<svelte:component this={iconMap.wrench} class="size-12 text-neutral-600" />
			</span>
			<p class="text-lg mb-2">No hay herramientas</p>
			<p class="text-sm mb-6">
				{#if statusFilter}
					No hay herramientas con estado "{filterOptions.find(f => f.value === statusFilter)?.label}".
				{:else}
					Aún no has registrado ninguna herramienta.
				{/if}
			</p>
			<button
				onclick={() => goto("/tools/new")}
				class="px-4 py-2 rounded-lg text-sm font-medium bg-amber-500 hover:bg-amber-400 text-neutral-950 cursor-pointer transition-colors inline-flex items-center gap-1.5"
			>
				<svelte:component this={iconMap.plus} class="size-4" />
				Cargar nuevo
			</button>
		</div>
	{:else}
		<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4">
			{#each items as archive}
				<ArchiveCard {archive} />
			{/each}
		</div>

		{#if totalPages > 1}
			<div class="flex items-center justify-center gap-3 pt-4">
				<button
					onclick={prevPage}
					disabled={page <= 1}
					class="px-3 py-1.5 rounded-lg text-sm bg-neutral-900 text-neutral-400 hover:bg-neutral-800 hover:text-neutral-200 disabled:opacity-30 disabled:cursor-not-allowed transition-colors inline-flex items-center gap-1"
				>
					<svelte:component this={iconMap['chevron-left']} class="size-4" />
					Anterior
				</button>
				<span class="text-sm text-neutral-500">
					{page} de {totalPages}
				</span>
				<button
					onclick={nextPage}
					disabled={page >= totalPages}
					class="px-3 py-1.5 rounded-lg text-sm bg-neutral-900 text-neutral-400 hover:bg-neutral-800 hover:text-neutral-200 disabled:opacity-30 disabled:cursor-not-allowed transition-colors inline-flex items-center gap-1"
				>
					Siguiente
					<svelte:component this={iconMap['chevron-right']} class="size-4" />
				</button>
			</div>
		{/if}

		{#if total > 0}
			<p class="text-center text-xs text-neutral-600">{total} herramienta{total !== 1 ? 's' : ''}</p>
		{/if}
	{/if}
</div>
