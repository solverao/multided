<script lang="ts">
  import "../app.css";
  import Sidebar from "$lib/components/Sidebar.svelte";
  import { theme } from "$lib/stores/theme.svelte";

  let { children } = $props();

  $effect(() => {
    theme.init();
  });
</script>

<div class="flex h-screen w-screen overflow-hidden bg-app-bg text-app-text">
  <Sidebar />

  <main class="flex-1 h-screen overflow-y-auto bg-app-bg relative">
    <div class="px-6 py-0 w-full">
      {@render children()}
    </div>
  </main>
</div>
