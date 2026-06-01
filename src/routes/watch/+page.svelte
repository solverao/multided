<script lang="ts">
	import { invoke } from "@tauri-apps/api/core";
	import { open } from "@tauri-apps/plugin-dialog";
	import { listen } from "@tauri-apps/api/event";
	import { iconMap } from "$lib/icons";
	import { onDestroy } from "svelte";

	let path = $state("");
	let debounce = $state(2);
	let watching = $state(false);
	let events = $state<{ time: string; type: string; msg: string }[]>([]);
	let unlisten: (() => void)[] = [];

	async function browse() {
		const dir = await open({ directory: true, multiple: false });
		if (dir && typeof dir === "string") path = dir;
	}

	async function start() {
		if (!path) return;
		events = [];
		try {
			const u1 = await listen("watch:started", () => add("start", "Vigilancia iniciada"));
			const u2 = await listen<{ count: number }>("watch:indexed", e => add("indexed", `${e.payload.count} archivos indexados`));
			const u3 = await listen<{ error: string }>("watch:error", e => add("error", e.payload.error));
			unlisten = [u1, u2, u3];
			await invoke("watch_directory", { path, debounce });
			watching = true;
		} catch (e) { add("error", String(e)); }
	}

	async function stop() {
		try { await invoke("stop_watching"); } catch (_) {}
		watching = false;
		unlisten.forEach(f => f());
		unlisten = [];
	}

	function add(type: string, msg: string) {
		const now = new Date().toLocaleTimeString();
		events = [...events, { time: now, type, msg }];
		if (events.length > 100) events = events.slice(-100);
	}

	onDestroy(() => { unlisten.forEach(f => f()); });
</script>

<div class="max-w-3xl mx-auto">
	<h1 class="text-2xl font-bold text-app-text mb-1">Watch mode</h1>
	<p class="text-app-text-dim text-sm mb-8">Vigila un directorio en tiempo real e indexa automáticamente los cambios.</p>

	<div class="bg-app-surface border border-app-border rounded-xl p-6 space-y-5">
		<div class="space-y-4">
			<div>
				<label for="watch-path" class="block text-sm font-medium text-app-text mb-1.5">Directorio</label>
				<div class="flex gap-2">
					<input id="watch-path" type="text" bind:value={path} placeholder="/ruta/a/vigilar" disabled={watching} class="flex-1 px-3 py-2 bg-app-bg border border-app-border rounded-lg text-sm text-app-text disabled:opacity-50 focus:outline-none focus:border-app-accent" />
					<button onclick={browse} disabled={watching} class="px-4 py-2 bg-app-accent/10 text-app-accent border border-app-accent/20 rounded-lg text-sm font-medium hover:bg-app-accent/20 disabled:opacity-40 transition-colors">Examinar</button>
				</div>
			</div>
			<div>
				<label for="debounce" class="block text-sm font-medium text-app-text mb-1.5">Debounce (segundos)</label>
				<input id="debounce" type="number" bind:value={debounce} min="1" max="30" disabled={watching} class="w-32 px-3 py-2 bg-app-bg border border-app-border rounded-lg text-sm disabled:opacity-50 focus:outline-none focus:border-app-accent" />
			</div>
		</div>

		<div class="flex gap-3">
			{#if !watching}
				<button onclick={start} disabled={!path} class="px-6 py-2.5 bg-app-accent text-white rounded-lg text-sm font-semibold hover:bg-app-accent/90 disabled:opacity-40 transition-colors">Iniciar vigilancia</button>
			{:else}
				<button onclick={stop} class="px-6 py-2.5 bg-red-500/10 text-red-400 border border-red-400/20 rounded-lg text-sm font-semibold hover:bg-red-500/20 transition-colors">Detener</button>
			{/if}
			{#if watching}
				<span class="flex items-center gap-1.5 text-sm text-emerald-400"><span class="w-2 h-2 rounded-full bg-emerald-400 animate-pulse"></span> Activo</span>
			{/if}
		</div>

		{#if events.length > 0}
			<div class="bg-app-bg border border-app-border/50 rounded-lg p-3 max-h-64 overflow-y-auto space-y-1">
				{#each events as e}
					<div class="flex items-start gap-2 text-xs">
						<span class="text-app-text-dim shrink-0">{e.time}</span>
						<span class={e.type === 'error' ? 'text-red-400' : 'text-app-text-dim'}>{e.msg}</span>
					</div>
				{/each}
			</div>
		{/if}
	</div>
</div>
