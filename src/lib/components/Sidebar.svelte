<script lang="ts">
	import { page } from "$app/stores";

	let isCollapsed = $state(false);
	let isDropdownOpen = $state(false);
	let isAjustesOpen = $state(false);
	let activeGroupId = $state('archivos');

	const menuGroups = [
		{
			id: 'archivos',
			name: 'Archivos',
			icon: '📁',
			items: [
				{ name: 'Listado', href: '/archive', icon: '📋' },
				{ name: 'Favoritos', href: '/archive/favorites', icon: '⭐' },
				{ name: 'Tags', href: '/archive/tags', icon: '🏷️' },
				{ name: 'Colecciones', href: '/archive/collections', icon: '📚' },
				{ name: 'Cargar nuevo', href: '/archive/new', icon: '➕', highlight: true },
			]
		},
		{
			id: 'tools',
			name: 'Tools',
			icon: '🛠️',
			items: [
				{ name: 'Listado', href: '/tools', icon: '📋' },
				{ name: 'Favoritos', href: '/tools/favorites', icon: '⭐' },
				{ name: 'Tags', href: '/tools/tags', icon: '🏷️' },
				{ name: 'Colecciones', href: '/tools/collections', icon: '📚' },
				{ name: 'Cargar nuevo', href: '/tools/new', icon: '➕', highlight: true },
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
	class="h-screen bg-zinc-900 border-r border-zinc-800 text-zinc-200 flex flex-col justify-between transition-all duration-300 ease-in-out select-none
	{isCollapsed ? 'w-16' : 'w-64'}"
>
	<div>
		<div class="p-4 flex items-center justify-between border-b border-zinc-800 h-16">
			{#if !isCollapsed}
				<span class="font-bold text-lg tracking-wider text-zinc-400 font-mono">TAURI_APP</span>
			{/if}
			<button 
				onclick={toggleSidebar} 
				class="p-1.5 rounded-lg bg-zinc-800 hover:bg-zinc-700 text-sm cursor-pointer transition-colors {isCollapsed ? 'mx-auto' : ''}"
				title={isCollapsed ? "Expandir" : "Colapsar"}
			>
				{isCollapsed ? '▶' : '◀'}
			</button>
		</div>

		<div class="relative px-2 pt-4">
			<button 
				onclick={toggleDropdown}
				class="flex items-center gap-2 px-3 py-2 rounded-lg bg-zinc-800 hover:bg-zinc-700 cursor-pointer transition-colors text-sm {isCollapsed ? 'mx-auto justify-center w-12' : 'w-full justify-between'}"
				title="{activeGroup.name}"
			>
				<span class="flex items-center gap-2 min-w-0">
					<span class="shrink-0">{activeGroup.icon}</span>
					{#if !isCollapsed}
						<span class="font-medium truncate">{activeGroup.name}</span>
					{/if}
				</span>
				{#if !isCollapsed}
					<span class="text-xs text-zinc-400 shrink-0">{isDropdownOpen ? '▴' : '▾'}</span>
				{/if}
			</button>
			
			{#if isDropdownOpen}
				<!-- svelte-ignore a11y_no_static_element_interactions -->
				<div class="fixed inset-0 z-10" onclick={() => isDropdownOpen = false} onkeydown={(e) => e.key === 'Escape' && (isDropdownOpen = false)} role="presentation"></div>
				<div class="absolute top-full left-2 mt-1 bg-zinc-800 border border-zinc-700 rounded-lg shadow-lg overflow-hidden z-20 {isCollapsed ? 'w-40' : 'right-2'}">
					{#each menuGroups as group}
						<button 
							onclick={() => selectGroup(group.id)}
							class="w-full flex items-center gap-2 px-3 py-2.5 text-left text-sm hover:bg-zinc-700 transition-colors {group.id === activeGroupId ? 'bg-zinc-700 text-white' : 'text-zinc-300'}"
						>
							<span>{group.icon}</span>
							<span>{group.name}</span>
						</button>
					{/each}
				</div>
			{/if}
		</div>

		<nav class="mt-4 px-2 space-y-1">
			{#each activeGroup.items as item, i}
				{#if (item as any).highlight}
					<div class="pt-2 mt-1 border-t border-zinc-800/50"></div>
				{/if}
				<a 
					href={item.href}
					class="flex items-center gap-4 px-3 py-3 rounded-xl transition-all duration-200 hover:bg-zinc-800 hover:text-white group {$page.url.pathname === item.href ? 'bg-zinc-800 text-white' : ''} {(item as any).highlight ? 'text-sky-400 hover:text-sky-300' : ''}"
				>
					<span class="text-xl min-w-[24px] text-center group-hover:scale-110 transition-transform">
						{item.icon}
					</span>
					
					{#if !isCollapsed}
						<span class="text-sm font-medium tracking-wide transition-opacity duration-200">
							{item.name}
						</span>
					{/if}
				</a>
			{/each}
		</nav>
	</div>

	<div class="border-t border-zinc-800 relative">
		<button 
			onclick={toggleAjustes}
			class="w-full p-4 flex items-center gap-3 h-16 overflow-hidden hover:bg-zinc-800/50 cursor-pointer transition-colors {isCollapsed ? 'justify-center' : ''}"
		>
			<div class="w-8 h-8 rounded-full bg-zinc-500/20 border border-zinc-500/40 flex items-center justify-center font-bold text-zinc-400 text-xs shrink-0">
				S
			</div>
			{#if !isCollapsed}
				<div class="flex flex-col text-xs truncate min-w-0">
					<span class="font-semibold text-zinc-300">Administrador</span>
					<span class="text-zinc-500 truncate">solvol@tauri.local</span>
				</div>
			{/if}
		</button>

		{#if isAjustesOpen}
			<!-- svelte-ignore a11y_no_static_element_interactions -->
			<div class="fixed inset-0 z-10" onclick={() => isAjustesOpen = false} onkeydown={() => {}} role="presentation"></div>
			<div class="absolute bottom-full left-2 right-2 mb-1 bg-zinc-800 border border-zinc-700 rounded-lg shadow-lg overflow-hidden z-20 {isCollapsed ? 'w-40 left-0' : ''}">
				<a 
					href="/settings"
					onclick={() => isAjustesOpen = false}
					class="flex items-center gap-2 px-3 py-2.5 text-sm text-zinc-300 hover:bg-zinc-700 transition-colors {$page.url.pathname === '/settings' ? 'bg-zinc-700 text-white' : ''}"
				>
					<span>⚙️</span>
					<span>Ajustes</span>
				</a>
			</div>
		{/if}
	</div>
</aside>
