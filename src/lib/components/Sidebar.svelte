<script lang="ts">
	import { page } from "$app/stores";
	import { iconMap } from "$lib/icons";

	let isCollapsed = $state(false);
	let isDropdownOpen = $state(false);
	let isAjustesOpen = $state(false);
	let activeGroupId = $state('archivos');

	const menuGroups = [
		{
			id: 'archivos',
			name: 'Archivos',
			icon: 'folder',
			items: [
				{ name: 'Listado', href: '/archive', icon: 'list' },
				{ name: 'Favoritos', href: '/archive/favorites', icon: 'star' },
				{ name: 'Tags', href: '/archive/tags', icon: 'tag' },
				{ name: 'Colecciones', href: '/archive/collections', icon: 'library' },
				{ name: 'Cargar nuevo', href: '/archive/new', icon: 'plus', highlight: true },
			]
		},
		{
			id: 'tools',
			name: 'Tools',
			icon: 'wrench',
			items: [
				{ name: 'Listado', href: '/tools', icon: 'list' },
				{ name: 'Favoritos', href: '/tools/favorites', icon: 'star' },
				{ name: 'Tags', href: '/tools/tags', icon: 'tag' },
				{ name: 'Colecciones', href: '/tools/collections', icon: 'library' },
				{ name: 'Cargar nuevo', href: '/tools/new', icon: 'plus', highlight: true },
			]
		}
	];

	const activeGroup = $derived(menuGroups.find(g => g.id === activeGroupId) ?? menuGroups[0]);

	$effect(() => {
		const path = $page.url.pathname;
		if (path.startsWith('/tools')) {
			activeGroupId = 'tools';
		} else if (path.startsWith('/archive')) {
			activeGroupId = 'archivos';
		}
	});

	function toggleSidebar() {
		isCollapsed = !isCollapsed;
		isDropdownOpen = false;
		isAjustesOpen = false;
	}

	function toggleDropdown() {
		isDropdownOpen = !isDropdownOpen;
	}

	function selectGroup(id: string) {
		activeGroupId = id;
		isDropdownOpen = false;
	}

	function toggleAjustes() {
		isAjustesOpen = !isAjustesOpen;
	}
</script>

<aside 
	class="h-screen bg-neutral-950 border-r border-neutral-800 text-neutral-300 flex flex-col justify-between transition-all duration-300 ease-in-out select-none
	{isCollapsed ? 'w-16' : 'w-64'}"
>
	<div>
		<div class="p-4 flex items-center justify-between border-b border-neutral-800 h-16">
			{#if !isCollapsed}
				<span class="font-semibold text-sm tracking-tight text-neutral-400">multided</span>
			{/if}
			<button 
				onclick={toggleSidebar} 
				class="p-1.5 rounded-md bg-neutral-900 hover:bg-neutral-800 text-xs cursor-pointer transition-colors {isCollapsed ? 'mx-auto' : ''}"
				title={isCollapsed ? "Expandir" : "Colapsar"}
			>
				{#if isCollapsed}
					{@const Icon = iconMap['chevron-right']}
					<Icon class="size-4" />
				{:else}
					{@const Icon = iconMap['chevron-left']}
					<Icon class="size-4" />
				{/if}
			</button>
		</div>

		<div class="relative px-2 pt-4">
			<button 
				onclick={toggleDropdown}
				class="flex items-center gap-2 px-3 py-2 rounded-md bg-neutral-900 hover:bg-neutral-800 cursor-pointer transition-colors text-sm {isCollapsed ? 'mx-auto justify-center w-12' : 'w-full justify-between'}"
				title="{activeGroup.name}"
			>
				<span class="flex items-center gap-2 min-w-0">
					<span class="shrink-0">
						<svelte:component this={iconMap[activeGroup.icon]} class="size-4" />
					</span>
					{#if !isCollapsed}
						<span class="font-medium truncate">{activeGroup.name}</span>
					{/if}
				</span>
				{#if !isCollapsed}
					<span class="text-xs text-neutral-500 shrink-0">
						<svelte:component this={iconMap['chevron-down']} class="size-3.5 transition-transform {isDropdownOpen ? 'rotate-180' : ''}" />
					</span>
				{/if}
			</button>
			
			{#if isDropdownOpen}
				<!-- svelte-ignore a11y_no_static_element_interactions -->
				<div class="fixed inset-0 z-10" onclick={() => isDropdownOpen = false} onkeydown={(e) => e.key === 'Escape' && (isDropdownOpen = false)} role="presentation"></div>
				<div class="absolute top-full left-2 mt-1 bg-neutral-900 border border-neutral-800 rounded-md shadow-md overflow-hidden z-20 {isCollapsed ? 'w-40' : 'right-2'}">
					{#each menuGroups as group}
						<button 
							onclick={() => selectGroup(group.id)}
							class="w-full flex items-center gap-2 px-3 py-2.5 text-left text-sm hover:bg-neutral-800 transition-colors {group.id === activeGroupId ? 'bg-neutral-800 text-white' : 'text-neutral-300'}"
						>
							<svelte:component this={iconMap[group.icon]} class="size-4" />
							<span>{group.name}</span>
						</button>
					{/each}
				</div>
			{/if}
		</div>

		<nav class="mt-4 px-2 space-y-1">
			{#each activeGroup.items as item, i}
				{#if (item as any).highlight}
					<div class="pt-2 mt-1 border-t border-neutral-800/50"></div>
				{/if}
				<a 
					href={item.href}
					class="flex items-center gap-4 px-3 py-3 rounded-lg transition-all duration-200 hover:bg-neutral-800 hover:text-neutral-100 group {$page.url.pathname === item.href ? 'bg-neutral-800 text-neutral-100' : ''} {(item as any).highlight ? 'text-amber-400 hover:text-amber-300' : ''}"
				>
					<span class="min-w-[24px] text-center group-hover:scale-110 transition-transform">
						<svelte:component this={iconMap[item.icon]} class="size-5" />
					</span>
					
					{#if !isCollapsed}
						<span class="text-sm font-medium transition-opacity duration-200">
							{item.name}
						</span>
					{/if}
				</a>
			{/each}
		</nav>
	</div>

	<div class="border-t border-neutral-800 relative">
		<button 
			onclick={toggleAjustes}
			class="w-full p-4 flex items-center gap-3 h-16 overflow-hidden hover:bg-neutral-900/50 cursor-pointer transition-colors {isCollapsed ? 'justify-center' : ''}"
		>
			<div class="w-8 h-8 rounded-full bg-neutral-700/30 border border-neutral-600/40 flex items-center justify-center font-bold text-neutral-400 text-xs shrink-0">
				S
			</div>
			{#if !isCollapsed}
				<div class="flex flex-col text-xs truncate min-w-0">
					<span class="font-semibold text-neutral-300">Administrador</span>
					<span class="text-neutral-500 truncate">solvol@tauri.local</span>
				</div>
			{/if}
		</button>

		{#if isAjustesOpen}
			<!-- svelte-ignore a11y_no_static_element_interactions -->
			<div class="fixed inset-0 z-10" onclick={() => isAjustesOpen = false} onkeydown={() => {}} role="presentation"></div>
			<div class="absolute bottom-full left-2 right-2 mb-1 bg-neutral-900 border border-neutral-800 rounded-md shadow-md overflow-hidden z-20 {isCollapsed ? 'w-40 left-0' : ''}">
				<a 
					href="/settings"
					onclick={() => isAjustesOpen = false}
					class="flex items-center gap-2 px-3 py-2.5 text-sm text-neutral-300 hover:bg-neutral-800 transition-colors {$page.url.pathname === '/settings' ? 'bg-neutral-800 text-white' : ''}"
				>
					<svelte:component this={iconMap.settings} class="size-4" />
					<span>Ajustes</span>
				</a>
			</div>
		{/if}
	</div>
</aside>
