<script lang="ts">
	import type { Snippet } from 'svelte';

	interface Props {
		title?: string;
		children: Snippet;          // Cuerpo de la tarjeta
		footer?: Snippet;           // Zona opcional para botones de acción
	}

	let { title, children, footer }: Props = $props();
</script>

<div class="rounded-lg border border-neutral-800 bg-neutral-900/50 p-6 shadow-lg">
	{#if title}
		<h3 class="mb-3 text-lg font-semibold text-neutral-200">
			{title}
		</h3>
	{/if}

	<div class="text-neutral-400 text-sm leading-relaxed">
		{@render children()}
	</div>

	{#if footer}
		<div class="mt-6 flex justify-end gap-3 border-t border-neutral-800 pt-4">
			{@render footer()}
		</div>
	{/if}
</div>