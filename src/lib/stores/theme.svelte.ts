type Theme = 'light' | 'dark' | 'system';

let current = $state<Theme>('system');

function resolveTheme(): 'light' | 'dark' {
	if (current === 'system') {
		if (typeof window !== 'undefined' && window.matchMedia('(prefers-color-scheme: dark)').matches) {
			return 'dark';
		}
		return 'light';
	}
	return current;
}

function apply() {
	if (typeof document === 'undefined') return;
	const resolved = resolveTheme();
	document.documentElement.classList.toggle('dark', resolved === 'dark');
}

export const theme = {
	get current() {
		return current;
	},
	get resolved() {
		return resolveTheme();
	},
	set(t: Theme) {
		current = t;
		if (typeof localStorage !== 'undefined') localStorage.setItem('theme', t);
		apply();
	},
	init() {
		if (typeof localStorage !== 'undefined') {
			const stored = localStorage.getItem('theme') as Theme | null;
			if (stored) current = stored;
		}
		apply();
		if (typeof window !== 'undefined') {
			window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', apply);
		}
	}
};
