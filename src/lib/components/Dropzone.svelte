<script lang="ts">
	import { invoke } from "@tauri-apps/api/core";
	import { open } from "@tauri-apps/plugin-dialog";
	import { iconMap } from "$lib/icons";

	interface DuplicateArchiveRef {
		id: number;
		name: string;
		category_name: string | null;
	}

	interface DuplicateInfo {
		blob_id: number;
		existing_archives: DuplicateArchiveRef[];
	}

	export interface FileEntry {
		path: string;
		checksum: string;
		size: number;
		mime_type: string | null;
		extension: string | null;
		original_name: string;
		uploading: boolean;
		duplicate: DuplicateInfo | null;
	}

	interface Props {
		files: FileEntry[];
		onchange: (files: FileEntry[]) => void;
	}

	let { files = $bindable([] as FileEntry[]), onchange }: Props = $props();

	async function selectFiles() {
		const selected = await open({
			multiple: true,
			title: "Seleccionar archivos",
		});

		if (!selected) return;

		const paths = typeof selected === "string" ? [selected] : selected;

		for (const path of paths) {
			const exists = files.some((f) => f.path === path);
			if (exists) continue;

			const placeholder: FileEntry = {
				path,
				checksum: "",
				size: 0,
				mime_type: null,
				extension: null,
				original_name: path.split("/").pop() ?? path,
				uploading: true,
				duplicate: null,
			};
			files = [...files, placeholder];
			onchange(files);

			try {
				const meta: Omit<FileEntry, "uploading" | "duplicate"> = await invoke("compute_checksum", { path });
				const dup: DuplicateInfo | null = await invoke("check_duplicate", { checksum: meta.checksum });
				files = files.map((f) =>
					f.path === path ? { ...meta, uploading: false, duplicate: dup } : f
				);
			} catch (e) {
				console.error("Error reading file:", e);
				files = files.filter((f) => f.path !== path);
			}
			onchange(files);
		}
	}

	function removeFile(index: number) {
		files = files.filter((_, i) => i !== index);
		onchange(files);
	}

	function formatSize(bytes: number): string {
		if (bytes < 1024) return `${bytes} B`;
		if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
		if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
		return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
	}
</script>

<div class="space-y-3">
	<div class="text-sm font-medium text-zinc-300">Archivos</div>

	<button
		type="button"
		onclick={selectFiles}
		class="w-full flex flex-col items-center justify-center gap-2 p-8 rounded-lg border-2 border-dashed border-neutral-700 hover:border-amber-500/50 hover:bg-neutral-900/40 cursor-pointer transition-all duration-200 text-neutral-500 hover:text-neutral-300"
	>
		<span class="text-3xl">
			<svelte:component this={iconMap.paperclip} class="size-9" />
		</span>
		<span class="text-sm">Soltar archivos aquí o hacer clic</span>
	</button>

	{#if files.length > 0}
		<div class="space-y-2">
			{#each files as file, i}
				<div class="rounded-lg bg-neutral-900/50 border {file.duplicate ? 'border-amber-500/30' : 'border-neutral-800/50'} overflow-hidden">
					<div class="flex items-center gap-3 p-3">
						<span class="text-lg shrink-0">
							{#if file.duplicate}
								{@const AlertIcon = iconMap['triangle-alert']}
								<AlertIcon class="size-5" />
							{:else}
								{@const FileIcon = iconMap.file}
								<FileIcon class="size-5" />
							{/if}
						</span>
						<div class="flex-1 min-w-0">
							<div class="text-sm text-neutral-300 truncate">{file.original_name}</div>
							<div class="text-xs text-neutral-500">
								{#if file.uploading}
									Calculando...
								{:else}
									{formatSize(file.size)}
									{#if file.mime_type} · {file.mime_type}{/if}
								{/if}
							</div>
						</div>
						<button
							type="button"
							onclick={() => removeFile(i)}
							class="p-1 rounded-md text-neutral-500 hover:text-red-400 hover:bg-red-400/10 cursor-pointer transition-colors"
						>
							<svelte:component this={iconMap.x} class="size-4" />
						</button>
					</div>

					{#if file.duplicate && file.duplicate.existing_archives.length > 0}
						<div class="px-3 pb-2 pt-0">
							<div class="text-xs text-amber-400/80 font-medium mb-1">Este archivo ya existe en:</div>
							<div class="flex flex-wrap gap-1">
								{#each file.duplicate.existing_archives as ref}
									<span class="inline-flex items-center gap-1 px-1.5 py-0.5 rounded bg-amber-500/10 text-amber-400/80 text-[11px]">
										{ref.name}
										{#if ref.category_name}
											<span class="text-amber-500/40">· {ref.category_name}</span>
										{/if}
									</span>
								{/each}
							</div>
							<div class="text-[10px] text-neutral-600 mt-1">
								Se vinculará al mismo blob. No se duplicará en disco.
							</div>
						</div>
					{/if}
				</div>
			{/each}
		</div>
	{/if}
</div>
