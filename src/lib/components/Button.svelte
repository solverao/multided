<script lang="ts">
	import type { Snippet } from 'svelte';

	// Definimos los tipos de las propiedades (Props)
	interface Props {
		variant?: 'primary' | 'secondary' | 'danger';
		type?: 'button' | 'submit';
		onclick?: (event: MouseEvent) => void;
		children: Snippet; // Esto permite pasar texto o iconos dentro del botón
	}

	// Declaramos las props usando la runa $props() con valores por defecto
	let { 
		variant = 'primary', 
		type = 'button', 
		onclick, 
		children 
	}: Props = $props();

	// Mapeamos las variantes a clases puras de Tailwind v4
	const baseStyles = "px-4 py-2 rounded-lg font-medium transition-all duration-200 cursor-pointer focus:outline-none focus:ring-2 focus:ring-offset-2 active:scale-98 disabled:opacity-50";
	
	const variants = {
		primary: "bg-amber-500 hover:bg-amber-400 text-neutral-950 focus:ring-amber-400",
		secondary: "bg-neutral-800 hover:bg-neutral-700 text-neutral-200 focus:ring-neutral-700",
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