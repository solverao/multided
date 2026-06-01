<script lang="ts">
	import { page } from "$app/stores";
	import { iconMap } from "$lib/icons";

	interface Props {
		collapsed?: boolean;
	}

	let { collapsed = false }: Props = $props();

	let isDropdownOpen = $state(false);
	let isAjustesOpen = $state(false);
	let activeGroupId = $state('archivos');

	const menuGroups = [
		{
			id: 'archivos',
			name: 'Archivos',
			icon: 'folder',
			items: [
				{ name: 'Listado', href: '/archive', icon: 'list', section: 'explorar' },
				{ name: 'Favoritos', href: '/archive/favorites', icon: 'star', section: 'explorar' },
				{ name: 'Tags', href: '/archive/tags', icon: 'tag', section: 'explorar' },
				{ name: 'Colecciones', href: '/archive/collections', icon: 'library', section: 'explorar' },
				{ name: 'Duplicados', href: '/duplicates', icon: 'git-compare', section: 'explorar' },
				{ name: 'Escanear', href: '/scan', icon: 'search', section: 'acciones' },
				{ name: 'Vigilar', href: '/watch', icon: 'eye', section: 'acciones' },
				{ name: 'Thumbnails', href: '/thumbnails', icon: 'camera', section: 'acciones' },
				{ name: 'Verificar', href: '/verify', icon: 'shield-check', section: 'acciones' },
				{ name: 'Cargar nuevo', href: '/archive/new', icon: 'plus', section: 'acciones' },
			]
		},
		{
			id: 'tools',
			name: 'Tools',
			icon: 'wrench',
			items: [
				{ name: 'Listado', href: '/tools', icon: 'list', section: 'explorar' },
				{ name: 'Favoritos', href: '/tools/favorites', icon: 'star', section: 'explorar' },
				{ name: 'Tags', href: '/tools/tags', icon: 'tag', section: 'explorar' },
				{ name: 'Colecciones', href: '/tools/collections', icon: 'library', section: 'explorar' },
				{ name: 'Cargar nuevo', href: '/tools/new', icon: 'plus', section: 'acciones' },
			]
		}
	];

	const activeGroup = $derived(menuGroups.find(g => g.id === activeGroupId) ?? menuGroups[0]);

	const exploreItems = $derived(activeGroup.items.filter(i => (i as any).section !== 'acciones'));
	const actionItems = $derived(activeGroup.items.filter(i => (i as any).section === 'acciones'));

	$effect(() => {
		const path = $page.url.pathname;
		if (path.startsWith('/tools')) {
			activeGroupId = 'tools';
		} else if (path.startsWith('/archive')) {
			activeGroupId = 'archivos';
		}
	});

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
	data-tauri-drag-region
	class="h-screen bg-app-bg border-r border-app-border text-app-text flex flex-col justify-between transition-all duration-300 ease-in-out select-none {collapsed ? 'w-16' : 'w-64'}"
>
	<div class="flex flex-col h-full">
		<!-- Header: group selector -->
		<div class="flex items-center gap-1 px-2 pt-0.5 pb-1">
			<div class="relative flex-1">
				<button 
					data-tauri-drag-region="false"
					onclick={toggleDropdown}
					class="flex items-center gap-2 p-2 rounded-lg hover:bg-app-hover cursor-pointer transition-colors text-sm {collapsed ? 'mx-auto justify-center w-11 h-10' : 'w-full justify-between'}"
					title={activeGroup.name}
				>
					<span class="flex items-center gap-2 min-w-0">
						<span class="shrink-0 {collapsed ? '' : 'ml-0.5'}">
							<svelte:component this={iconMap[activeGroup.icon]} class="size-5" />
						</span>
						<span class="font-medium truncate whitespace-nowrap overflow-hidden transition-opacity duration-200 {collapsed ? 'opacity-0 w-0' : 'opacity-100'}">
							{activeGroup.name}
						</span>
					</span>
					<span class="text-xs text-app-text-dim shrink-0 transition-opacity duration-200 {collapsed ? 'opacity-0 w-0 hidden' : 'opacity-100'}">
						<svelte:component this={iconMap['chevron-down']} class="size-3.5 transition-transform duration-200 {isDropdownOpen ? 'rotate-180' : ''}" />
					</span>
				</button>
				
				{#if isDropdownOpen}
					<!-- svelte-ignore a11y_no_static_element_interactions -->
					<div class="fixed inset-0 z-10" onclick={() => isDropdownOpen = false} onkeydown={(e) => e.key === 'Escape' && (isDropdownOpen = false)} role="presentation"></div>
					<div class="absolute top-full left-1 mt-1 bg-app-surface border border-app-border rounded-lg shadow-lg overflow-hidden z-20 w-44">
						{#each menuGroups as group}
							<button 
								data-tauri-drag-region="false"
								onclick={() => selectGroup(group.id)}
								class="w-full flex items-center gap-3 px-3.5 py-2.5 text-left text-sm hover:bg-app-hover transition-colors {group.id === activeGroupId ? 'bg-app-hover/80 font-medium text-app-text' : 'text-app-text'}"
							>
								<svelte:component this={iconMap[group.icon]} class="size-4.5" />
								<span>{group.name}</span>
							</button>
						{/each}
					</div>
				{/if}
			</div>
		</div>

		<!-- Navigation -->
			<nav class="flex-1 flex flex-col px-2 mt-1 overflow-hidden">
			<!-- Explore section -->
			{#if exploreItems.length > 0}
				<div class="mb-0.5">
					<div class="px-2 pt-3 pb-1 text-[10px] font-semibold uppercase tracking-widest text-app-text-dim/60 {collapsed ? 'text-center px-0' : ''}">
						{#if collapsed}
							<span class="block text-center text-[9px] tracking-widest">···</span>
						{:else}
							Explorar
						{/if}
					</div>
					<div class="space-y-0.5">
						{#each exploreItems as item}
							<a 
								data-tauri-drag-region="false"
								href={item.href}
								title={collapsed ? item.name : ''}
								class="flex items-center rounded-lg transition-all duration-200 hover:bg-app-hover group {collapsed ? 'justify-center p-2.5 w-11 h-10 mx-auto' : 'gap-3 px-3 py-2'} {$page.url.pathname === item.href ? 'bg-app-hover/60 text-app-text shadow-sm' : 'text-app-text-muted hover:text-app-text'}"
							>
								<span class="shrink-0 inline-flex items-center justify-center group-hover:scale-105 transition-transform duration-150">
									<svelte:component this={iconMap[item.icon]} class="size-5" />
								</span>
								<span class="text-sm font-medium transition-opacity duration-200 truncate {collapsed ? 'opacity-0 w-0 hidden' : 'opacity-100'}">
									{item.name}
								</span>
							</a>
						{/each}
					</div>
				</div>
			{/if}

			<!-- Actions section -->
			{#if actionItems.length > 0}
				<div class="mt-auto">
					<div class="pt-3 pb-1">
						<hr class="border-app-border/40 mx-2 {collapsed ? 'mx-3' : ''}" />
						{#if !collapsed}
							<div class="px-2 pt-1.5 pb-1 text-[10px] font-semibold uppercase tracking-widest text-app-text-dim/60">Acciones</div>
						{/if}
					</div>
					<div class="space-y-0.5">
						{#each actionItems as item}
							<a 
								data-tauri-drag-region="false"
								href={item.href}
								title={collapsed ? item.name : ''}
								class="flex items-center rounded-lg transition-all duration-200 group {collapsed ? 'justify-center p-2.5 w-11 h-10 mx-auto' : 'gap-3 px-3 py-2'} {$page.url.pathname === item.href ? 'bg-app-accent/15 text-app-accent shadow-sm' : 'text-app-accent hover:text-app-accent-subtle hover:bg-app-accent/5'}"
							>
								<span class="shrink-0 inline-flex items-center justify-center group-hover:scale-110 transition-transform duration-150">
									<svelte:component this={iconMap[item.icon]} class="size-5" />
								</span>
								<span class="text-sm font-medium transition-opacity duration-200 truncate {collapsed ? 'opacity-0 w-0 hidden' : 'opacity-100'}">
									{item.name}
								</span>
							</a>
						{/each}
					</div>
				</div>
			{/if}
		</nav>
	</div>

	<!-- Footer: user + settings -->
	<div class="border-t border-app-border relative shrink-0">
		<button 
			data-tauri-drag-region="false"
			onclick={toggleAjustes}
			class="w-full px-3 py-2.5 flex items-center overflow-hidden hover:bg-app-hover/50 cursor-pointer transition-colors {collapsed ? 'justify-center py-3' : 'gap-3'}"
			title="Ajustes y cuenta"
		>
			<div class="w-8 h-8 rounded-full bg-app-accent/15 border-2 border-app-accent/30 flex items-center justify-center font-bold text-sm text-app-accent shrink-0 {collapsed ? '' : ''}">
				A
			</div>
			<span class="flex flex-col text-xs truncate min-w-0 transition-opacity duration-200 {collapsed ? 'opacity-0 w-0 hidden' : 'opacity-100'}">
				<span class="font-semibold text-app-text text-sm leading-tight">Administrador</span>
				<span class="text-app-text-dim text-[11px] leading-tight truncate">solvol@tauri.local</span>
			</span>
			{#if !collapsed}
				<span class="ml-auto shrink-0 text-app-text-dim">
					<svelte:component this={iconMap['chevron-down']} class="size-3.5 transition-transform duration-200 {isAjustesOpen ? 'rotate-180' : ''}" />
				</span>
			{/if}
		</button>

		{#if isAjustesOpen}
			<!-- svelte-ignore a11y_no_static_element_interactions -->
			<div class="fixed inset-0 z-10" onclick={() => isAjustesOpen = false} onkeydown={() => {}} role="presentation"></div>
			<div class="absolute bottom-full left-2 right-2 mb-1.5 bg-app-surface border border-app-border rounded-lg shadow-lg overflow-hidden z-20 {collapsed ? 'w-44 left-0' : 'w-52'}">
				<a 
					data-tauri-drag-region="false"
					href="/settings"
					onclick={() => isAjustesOpen = false}
					class="flex items-center gap-3 px-3.5 py-2.5 text-sm hover:bg-app-hover transition-colors {$page.url.pathname === '/settings' ? 'bg-app-hover/80 font-medium text-app-text' : 'text-app-text'}"
				>
					<svelte:component this={iconMap.settings} class="size-4.5" />
					<span>Ajustes</span>
				</a>
			</div>
		{/if}
	</div>
</aside>
