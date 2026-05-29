<script lang="ts">
	import type { Snippet } from 'svelte';

	interface Props {
		variant?: 'primary' | 'secondary' | 'danger';
		type?: 'button' | 'submit';
		onclick?: (event: MouseEvent) => void;
		children: Snippet;
	}

	let { 
		variant = 'primary', 
		type = 'button', 
		onclick, 
		children 
	}: Props = $props();

	const baseStyles = "px-4 py-2 rounded-lg font-medium transition-all duration-200 cursor-pointer focus:outline-none focus:ring-2 focus:ring-offset-2 active:scale-98 disabled:opacity-50";
	
	const variants = {
		primary: "bg-app-accent hover:bg-app-accent-hover text-app-accent-text focus:ring-app-accent",
		secondary: "bg-app-surface hover:bg-app-hover text-app-text focus:ring-app-border",
		danger: "bg-red-600 hover:bg-red-500 text-white focus:ring-red-500"
	};
</script>

<button 
	{type} 
	{onclick}
	class="{baseStyles} {variants[variant]}"
>
	{@render children()}
</button>
