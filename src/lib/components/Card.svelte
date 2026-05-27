<script lang="ts">
	import type { Snippet } from 'svelte';

	interface Props {
		title?: string;
		children: Snippet;          // Cuerpo de la tarjeta
		footer?: Snippet;           // Zona opcional para botones de acción
	}

	let { title, children, footer }: Props = $props();
</script>

<div class="rounded-xl border border-slate-800 bg-slate-900/50 p-6 shadow-xl backdrop-blur-md">
	{#if title}
		<h3 class="mb-3 text-xl font-bold tracking-tight text-slate-100">
			{title}
		</h3>
	{/if}

	<div class="text-slate-400 text-sm leading-relaxed">
		{@render children()}
	</div>

	{#if footer}
		<div class="mt-6 flex justify-end gap-3 border-t border-slate-800 pt-4">
			{@render footer()}
		</div>
	{/if}
</div>