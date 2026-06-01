<script lang="ts">
  import "../app.css";
  import Sidebar from "$lib/components/Sidebar.svelte";
  import { theme } from "$lib/stores/theme.svelte";
  import { iconMap } from "$lib/icons";
  import { page } from "$app/stores";
  import { getCurrentWindow } from "@tauri-apps/api/window";

  let { children } = $props();

  const win = getCurrentWindow();
  let maximized = $state(false);
  let isSidebarCollapsed = $state(false);

  const pageTitle = $derived(buildPageTitle($page.url.pathname));

  function buildPageTitle(pathname: string): string {
    const segments = pathname.split('/').filter(Boolean);
    if (segments.length === 0) return 'Inicio';
    const group = segments[0] === 'archive' ? 'Archivos' : segments[0] === 'tools' ? 'Tools' : null;
    if (group === null) {
      const map: Record<string, string> = {
        'scan': 'Escanear',
        'settings': 'Ajustes',
        'thumbnails': 'Thumbnails',
        'duplicates': 'Duplicados',
        'verify': 'Verificar',
        'watch': 'Vigilar',
      };
      return map[segments[0]] ?? segments[0].charAt(0).toUpperCase() + segments[0].slice(1);
    }
    const sub = segments[1];
    const map: Record<string, string> = {
      'favorites': 'Favoritos',
      'tags': 'Tags',
      'collections': 'Colecciones',
      'new': 'Cargar nuevo',
      'scan': 'Escanear',
    };
    const subLabel = sub ? map[sub] ?? sub.charAt(0).toUpperCase() + sub.slice(1)
      : segments.length > 1 ? 'Detalle' : 'Listado';
    return `${group} · ${subLabel}`;
  }

  function minimize() {
    win.minimize();
  }
  async function toggleMax() {
    await win.toggleMaximize();
    maximized = await win.isMaximized();
  }
  function close() {
    win.close();
  }

  function toggleSidebar() {
    isSidebarCollapsed = !isSidebarCollapsed;
  }

  $effect(() => {
    theme.init();
  });
</script>

<div class="flex h-screen w-screen bg-app-bg text-app-text rounded-xl overflow-hidden">
  <Sidebar collapsed={isSidebarCollapsed} />

  <main class="flex-1 h-screen flex flex-col bg-app-bg min-w-0">
    <div
      data-tauri-drag-region
      class="h-10 shrink-0 flex items-center px-4 border-b border-app-border"
    >
      <div class="flex-1 flex items-center min-w-0">
        <span class="text-xs text-app-text-dim truncate select-none">{pageTitle}</span>
      </div>
      <div class="flex items-center">
        <div class="flex items-center gap-1">
        <button
          data-tauri-drag-region="false"
          onclick={toggleSidebar}
          class="p-1.5 rounded-md hover:bg-app-hover cursor-pointer transition-colors"
          title={isSidebarCollapsed ? "Mostrar sidebar" : "Ocultar sidebar"}
        >
          <svelte:component
            this={isSidebarCollapsed ? iconMap['panel-left-open'] : iconMap['panel-left-close']}
            class="size-3.5"
          />
        </button>
        <span class="w-px h-4 bg-app-border-strong/30 mx-0.5"></span>
        <button
            data-tauri-drag-region="false"
            onclick={minimize}
            class="p-1.5 rounded-md hover:bg-app-hover cursor-pointer transition-colors"
            title="Minimizar"
          >
            <svelte:component this={iconMap.minus} class="size-3.5" />
          </button>
          <button
            data-tauri-drag-region="false"
            onclick={toggleMax}
            class="p-1.5 rounded-md hover:bg-app-hover cursor-pointer transition-colors"
            title={maximized ? "Restaurar" : "Maximizar"}
          >
            <svelte:component
              this={maximized ? iconMap.copy : iconMap.square}
              class="size-3"
            />
          </button>
          <button
            data-tauri-drag-region="false"
            onclick={close}
            class="p-1.5 rounded-md hover:bg-red-500 hover:text-white cursor-pointer transition-colors"
            title="Cerrar"
          >
            <svelte:component this={iconMap.x} class="size-3.5" />
          </button>
        </div>
      </div>
    </div>
    <div class="flex-1 overflow-y-auto">
      <div class="px-6 py-5 w-full">
        {@render children()}
      </div>
    </div>
  </main>
</div>
