# AGENTS.md

## Project

Tauri v2 desktop app with SvelteKit (SPA mode) + TypeScript + Tailwind CSS v4 frontend, Rust backend.

## Package manager

**pnpm** — use `pnpm`, not npm or yarn. The workspace file (`pnpm-workspace.yaml`) disables builds for the `esbuild` package.

## Dev commands

- `pnpm dev` — Vite dev server (port 1420, strict port)
- `pnpm build` — frontend-only Vite build (outputs to `build/`)
- `pnpm check` — type-check: `svelte-kit sync && svelte-check --tsconfig ./tsconfig.json`
- `pnpm tauri dev` — full Tauri dev (starts Vite dev server automatically)
- `pnpm tauri build` — full Tauri production build (runs `pnpm build` first)

## Architecture

- **Frontend** (`src/`): SvelteKit SPA via `@sveltejs/adapter-static` with `fallback: "index.html"`. SSR is disabled (`export const ssr = false` in `src/routes/+layout.ts`).
- **Backend** (`src-tauri/`): Rust crate `multided` with lib name `multided_lib` (suffixed to avoid Windows binary conflicts). Entrypoint: `main.rs` → `lib.rs`.
- **Tauri config** (`src-tauri/tauri.conf.json`): dev URL is `http://localhost:1420`, frontend dist is `../build`.
- **Routes**: `/` (root layout with sidebar), `/archive`, `/tools`.
- **Components**: `$lib/components/` — import with `$lib/components/Foo.svelte`.

## Tailwind v4

No `tailwind.config.*` file. Tailwind v4 uses the `@tailwindcss/vite` Vite plugin. Configuration lives in CSS: `src/app.css` has `@import "tailwindcss"`.

## Rust / Tauri notes

- Rust commands are defined in `src-tauri/src/lib.rs`. Register them in `.invoke_handler(tauri::generate_handler![...])`.
- `tauri-plugin-opener` is registered (for opening URLs/ files).
- Capabilities are in `src-tauri/capabilities/default.json`. Add permissions there when using Tauri plugin APIs.

## Frontend quirks

- Vite's `clearScreen: false` — don't remove it, it prevents Vite from obscuring Rust compiler errors.
- Port 1420 is fixed (`strictPort: true`). If it's in use, the dev server fails rather than picking another port.
- `src-tauri/` is excluded from Vite's file watcher to avoid unnecessary rebuilds.
