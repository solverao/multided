<script lang="ts">
	import { invoke } from "@tauri-apps/api/core";
	import { iconMap } from "$lib/icons";

	interface CategoryTree {
		id: number;
		name: string;
		slug: string;
		icon: string | null;
		parent_id: number | null;
		sort_order: number;
		is_active: boolean;
		description: string | null;
		children: CategoryTree[];
	}

	interface Props {
		selectedCategoryId: number | null;
		onchange: (id: number | null) => void;
	}

	let { selectedCategoryId, onchange }: Props = $props();

	let categories = $state<CategoryTree[]>([]);
	let loading = $state(true);
	let expandedId = $state<number | null>(null);

	$effect(() => {
		invoke<CategoryTree[]>("get_categories")
			.then((cats) => {
				categories = cats;
				loading = false;
			})
			.catch((e) => {
				console.error("Error loading categories:", e);
				loading = false;
			});
	});

	function selectParent(parent: CategoryTree) {
		if (expandedId === parent.id) {
			expandedId = null;
			selectedCategoryId = null;
			onchange(null);
		} else {
			expandedId = parent.id;
			selectedCategoryId = parent.id;
			onchange(parent.id);
		}
	}

	function selectChild(cat: CategoryTree) {
		if (selectedCategoryId === cat.id) {
			selectedCategoryId = null;
			onchange(null);
		} else {
			selectedCategoryId = cat.id;
			onchange(cat.id);
		}
	}
</script>

<div class="space-y-3">
	<div class="text-sm font-medium text-neutral-300">Categoría</div>

	{#if loading}
		<div class="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 gap-3">
			{#each Array(6) as _}
				<div class="h-24 rounded-lg bg-neutral-900/50 animate-pulse"></div>
			{/each}
		</div>
	{:else}
		<div class="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 gap-3">
			{#each categories as parent}
				<button
					onclick={() => selectParent(parent)}
					type="button"
					class="text-left p-4 rounded-lg border transition-all duration-200 cursor-pointer
						{expandedId === parent.id
							? 'border-amber-500/60 bg-amber-500/10 ring-1 ring-amber-500/30'
							: 'border-neutral-800 bg-neutral-900/40 hover:border-neutral-700 hover:bg-neutral-800'}"
				>
					<div class="flex items-center gap-2 mb-1">
						<span class="text-lg">{parent.icon ?? '📁'}</span>
						<span class="font-medium text-sm text-neutral-200">{parent.name}</span>
						{#if expandedId === parent.id}
							<span class="ml-auto">
								<svelte:component this={iconMap.x} class="size-4 text-amber-400" />
							</span>
						{/if}
					</div>
					{#if parent.description}
						<p class="text-xs text-neutral-500 line-clamp-2">{parent.description}</p>
					{/if}
				</button>
			{/each}
		</div>

		{@const expanded = categories.find(c => c.id === expandedId)}
		{#if expanded && expanded.children.length > 0}
			<div class="pt-1">
				<div class="flex flex-wrap gap-2">
					{#each expanded.children as child}
						<button
							onclick={() => selectChild(child)}
							type="button"
							class="px-3 py-1.5 rounded-lg text-xs font-medium transition-all duration-200 cursor-pointer
								{selectedCategoryId === child.id
									? 'bg-amber-500 text-neutral-950 ring-1 ring-amber-400'
									: 'bg-neutral-900/60 text-neutral-400 hover:bg-neutral-800 hover:text-neutral-200'}"
						>
							{child.name}
						</button>
					{/each}
				</div>
			</div>
		{/if}
	{/if}
</div>
