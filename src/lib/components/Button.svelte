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
		primary: "bg-sky-600 hover:bg-sky-500 text-white focus:ring-sky-500",
		secondary: "bg-slate-800 hover:bg-slate-700 text-slate-200 focus:ring-slate-700",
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