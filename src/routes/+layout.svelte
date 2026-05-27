<script lang="ts">
  import "../app.css";
  import Sidebar from "$lib/components/Sidebar.svelte";

  let { children } = $props();
</script>

<div class="flex h-screen w-screen overflow-hidden bg-zinc-900 text-zinc-100">
  <Sidebar />

  <main class="flex-1 h-screen overflow-y-auto bg-zinc-900 relative">
    <div class="p-4 w-full">
      {@render children()}
    </div>
  </main>
</div>
