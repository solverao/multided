<script lang="ts">
  import "../app.css";
  import Sidebar from "$lib/components/Sidebar.svelte";

  let { children } = $props();
</script>

<div class="flex h-screen w-screen overflow-hidden bg-neutral-950 text-neutral-200">
  <Sidebar />

  <main class="flex-1 h-screen overflow-y-auto bg-neutral-950 relative">
    <div class="p-4 w-full">
      {@render children()}
    </div>
  </main>
</div>
