<script lang="ts">
	import { theme } from "$lib/stores/theme.svelte";

	const themes = [
		{ value: 'light' as const, label: 'Claro', icon: '☀️' },
		{ value: 'dark' as const, label: 'Oscuro', icon: '🌙' },
		{ value: 'system' as const, label: 'Sistema', icon: '💻' },
	];
</script>

<div class="space-y-6">
	<h1 class="text-3xl font-bold text-app-text">Ajustes</h1>

	<div class="rounded-lg border border-app-border bg-app-surface p-6 max-w-md">
		<h2 class="text-lg font-semibold text-app-text mb-4">Tema</h2>
		<div class="flex gap-2">
			{#each themes as t}
				<button
					onclick={() => theme.set(t.value)}
					class="flex-1 flex flex-col items-center gap-1 px-4 py-3 rounded-lg text-sm font-medium transition-all cursor-pointer
						{theme.current === t.value
							? 'bg-app-accent text-app-accent-text shadow-sm'
							: 'bg-app-hover text-app-text-muted hover:text-app-text hover:bg-app-border'}"
				>
					<span class="text-xl">{t.icon}</span>
					<span>{t.label}</span>
				</button>
			{/each}
		</div>
	</div>
</div>
