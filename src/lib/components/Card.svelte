<script lang="ts">
	import type { Snippet } from 'svelte';

	interface Props {
		title?: string;
		children: Snippet;
		footer?: Snippet;
	}

	let { title, children, footer }: Props = $props();
</script>

<div class="rounded-lg border border-app-border bg-app-surface/50 p-6 shadow-lg">
	{#if title}
		<h3 class="mb-3 text-lg font-semibold text-app-text">
			{title}
		</h3>
	{/if}

	<div class="text-app-text-muted text-sm leading-relaxed">
		{@render children()}
	</div>

	{#if footer}
		<div class="mt-6 flex justify-end gap-3 border-t border-app-border pt-4">
			{@render footer()}
		</div>
	{/if}
</div>
