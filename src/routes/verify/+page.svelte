<script lang="ts">
	import { invoke } from "@tauri-apps/api/core";
	import { listen } from "@tauri-apps/api/event";
	import { iconMap } from "$lib/icons";
	import { onDestroy } from "svelte";

	interface FileStatus { archive_id: number; archive_name: string; blob_id: number; status: string }
	interface VerifyResult { total: number; ok: number; missing: number; modified: number; files: FileStatus[] }

	let running = $state(false);
	let progress = $state({ checked: 0, total: 0, current: "" });
	let result = $state<VerifyResult | null>(null);
	let prune = $state(false);
	let unlisten: (() => void)[] = [];

	async function start() {
		running = true; result = null;
		try {
			const u1 = await listen<{ checked: number; total: number; current: string }>("verify:progress", e => progress = e.payload);
			unlisten = [u1];
			const res: VerifyResult = await invoke("verify_integrity", { prune });
			result = res;
		} catch (e) { /* error in result */ } finally { running = false; }
	}

	function pct() { if (progress.total === 0) return 0; return Math.min(100, (progress.checked / progress.total) * 100); }

	onDestroy(() => unlisten.forEach(f => f()));
</script>

<div class="max-w-3xl mx-auto">
	<h1 class="text-2xl font-bold text-app-text mb-1">Verificar integridad</h1>
	<p class="text-app-text-dim text-sm mb-8">Re-hashea todos los archivos canónicos y detecta modificaciones, corrupciones o archivos faltantes.</p>

	<div class="bg-app-surface border border-app-border rounded-xl p-6 space-y-5">
		{#if !running && !result}
			<label class="flex items-center gap-2.5 cursor-pointer text-sm text-app-text">
				<input type="checkbox" bind:checked={prune} class="rounded border-app-border accent-app-accent" />
				Eliminar de la BD los archivos faltantes o modificados
			</label>
			<button onclick={start} class="px-6 py-2.5 bg-app-accent text-white rounded-lg text-sm font-semibold hover:bg-app-accent/90 transition-colors">Verificar</button>
		{:else if running}
			<div class="space-y-4">
				<div class="text-sm font-medium text-app-text">Verificando integridad...</div>
				<div class="w-full h-2 bg-app-bg rounded-full overflow-hidden"><div class="h-full bg-app-accent rounded-full transition-all" style="width:{pct()}%"></div></div>
				<div class="flex justify-between text-xs text-app-text-dim"><span>{progress.checked}/{progress.total}</span><span>{pct().toFixed(1)}%</span></div>
				{#if progress.current}<div class="text-xs text-app-text-dim truncate">{progress.current}</div>{/if}
			</div>
		{:else if result}
			<div class="space-y-5">
				<div class="flex items-center gap-3">
					<span class="w-10 h-10 rounded-full {result.modified + result.missing > 0 ? 'bg-red-500/15' : 'bg-green-500/15'} flex items-center justify-center">
						<svelte:component this={result.modified + result.missing > 0 ? iconMap['triangle-alert'] : iconMap.check} class="size-5 {result.modified + result.missing > 0 ? 'text-red-400' : 'text-green-500'}" />
					</span>
					<div class="text-sm text-app-text">{result.ok} OK, {result.missing} faltantes, {result.modified} modificados de {result.total}</div>
				</div>
				{#if result.files.length > 0}
					<div class="space-y-1 max-h-64 overflow-y-auto">
						{#each result.files as f}
							<div class="flex items-center gap-2 text-xs bg-app-bg border border-app-border/30 rounded-lg px-3 py-2">
								<span class={f.status === 'missing' ? 'text-red-400' : 'text-amber-400'}>{f.status === 'missing' ? 'FALTANTE' : 'MODIFICADO'}</span>
								<span class="text-app-text flex-1 truncate">{f.archive_name}</span>
								<a href="/archive/{f.archive_id}" class="text-app-accent hover:underline shrink-0">Ver</a>
							</div>
						{/each}
					</div>
				{/if}
				<button onclick={() => { result = null; progress = { checked: 0, total: 0, current: "" }; }} class="px-6 py-2.5 bg-app-accent text-white rounded-lg text-sm font-semibold hover:bg-app-accent/90 transition-colors">Re-verificar</button>
			</div>
		{/if}
	</div>
</div>
