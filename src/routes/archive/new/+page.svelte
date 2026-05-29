<script lang="ts">
	import { invoke } from "@tauri-apps/api/core";
	import { goto } from "$app/navigation";
	import CategorySelector from "$lib/components/CategorySelector.svelte";
	import Dropzone from "$lib/components/Dropzone.svelte";
	import type { FileEntry } from "$lib/components/Dropzone.svelte";

	let name = $state("");
	let author = $state("");
	let description = $state("");
	let status = $state("draft");
	let isPublic = $state(false);
	let categoryId = $state<number | null>(null);
	let files = $state<FileEntry[]>([]);

	let saving = $state(false);
	let error = $state("");

	async function handleSubmit(e: Event) {
		e.preventDefault();
		if (!name.trim()) {
			error = "El nombre es obligatorio";
			return;
		}

		error = "";
		saving = true;

		try {
			const uploadedIds: { id: number; checksum: string }[] = [];

			for (const file of files) {
				if (file.uploading) continue;
				const result: { id: number; checksum: string } = await invoke("upload_file", {
					path: file.path,
				});
				uploadedIds.push(result);
			}

			if (uploadedIds.length === 1) {
				await invoke("create_archive", {
					input: {
						name: name.trim(),
						author: author.trim() || null,
						description: description.trim() || null,
						categoryId,
						status,
						isPublic,
						archiveBlobId: uploadedIds[0].id,
					},
				});
			} else if (uploadedIds.length > 1) {
				const parent: { id: number } = await invoke("create_archive", {
					input: {
						name: name.trim(),
						author: author.trim() || null,
						description: description.trim() || null,
						categoryId,
						status,
						isPublic,
					},
				});

				for (let i = 0; i < uploadedIds.length; i++) {
					await invoke("create_archive", {
						input: {
							name: files[i].original_name,
							categoryId,
							status,
							isPublic,
							archiveBlobId: uploadedIds[i].id,
							parentId: parent.id,
						},
					});
				}
			} else {
				await invoke("create_archive", {
					input: {
						name: name.trim(),
						author: author.trim() || null,
						description: description.trim() || null,
						categoryId,
						status,
						isPublic,
					},
				});
			}

			goto("/archive");
		} catch (e: any) {
			error = typeof e === "string" ? e : (e?.message ?? "Error al guardar");
		} finally {
			saving = false;
		}
	}

	function clearForm() {
		if (!confirm("¿Está seguro de limpiar el formulario?")) return;
		name = "";
		author = "";
		description = "";
		status = "draft";
		isPublic = false;
		categoryId = null;
		files = [];
		error = "";
	}
</script>

<div class="max-w-4xl">
	<h1 class="text-3xl font-bold text-neutral-200 mb-8">Registrar Nuevo Archivo</h1>

	<form onsubmit={handleSubmit} class="space-y-6">
		<div class="grid grid-cols-1 md:grid-cols-2 gap-6">
			<div>
				<label for="name" class="block text-sm font-medium text-neutral-300 mb-1.5">Nombre</label>
				<input
					id="name"
					type="text"
					bind:value={name}
					placeholder="Nombre del archivo"
					class="w-full px-3 py-2 rounded-lg bg-neutral-900 border border-neutral-800 text-neutral-200 placeholder-neutral-500 focus:outline-none focus:ring-2 focus:ring-amber-500/50 focus:border-amber-500/50"
				/>
			</div>

			<div>
				<label for="author" class="block text-sm font-medium text-neutral-300 mb-1.5">Autor (opcional)</label>
				<input
					id="author"
					type="text"
					bind:value={author}
					placeholder="Nombre del autor"
					class="w-full px-3 py-2 rounded-lg bg-neutral-900 border border-neutral-800 text-neutral-200 placeholder-neutral-500 focus:outline-none focus:ring-2 focus:ring-amber-500/50 focus:border-amber-500/50"
				/>
			</div>
		</div>

		<CategorySelector
			selectedCategoryId={categoryId ?? null}
			onchange={(id) => (categoryId = id)}
		/>

		<Dropzone
			bind:files
			onchange={(f) => (files = f)}
		/>

		<div>
			<label for="description" class="block text-sm font-medium text-neutral-300 mb-1.5">Descripción</label>
			<textarea
				id="description"
				bind:value={description}
				rows={3}
				placeholder="Agregar una descripción del archivo..."
				class="w-full px-3 py-2 rounded-lg bg-neutral-900 border border-neutral-800 text-neutral-200 placeholder-neutral-500 focus:outline-none focus:ring-2 focus:ring-amber-500/50 focus:border-amber-500/50 resize-y"
			></textarea>
		</div>

		<div class="grid grid-cols-1 md:grid-cols-2 gap-6 items-center border-t border-neutral-800 pt-4">
			<div>
				<label for="status" class="block text-sm font-medium text-neutral-300 mb-1.5">Estado</label>
				<select
					id="status"
					bind:value={status}
					class="w-full px-3 py-2 rounded-lg bg-neutral-900 border border-neutral-800 text-neutral-200 focus:outline-none focus:ring-2 focus:ring-amber-500/50 focus:border-amber-500/50"
				>
					<option value="draft">Borrador</option>
					<option value="published">Publicado</option>
					<option value="archived">Archivado</option>
				</select>
			</div>

			<div class="flex items-center gap-3 mt-6 md:mt-0 md:pt-5">
				<button
					type="button"
					onclick={() => (isPublic = !isPublic)}
					class="relative inline-flex h-6 w-11 items-center rounded-full transition-colors cursor-pointer {isPublic ? 'bg-amber-500' : 'bg-neutral-700'}"
					role="switch"
					aria-checked={isPublic}
					aria-label="Hacer público"
				>
					<span
						class="inline-block h-4 w-4 transform rounded-full bg-white transition-transform {isPublic ? 'translate-x-6' : 'translate-x-1'}"
					></span>
				</button>
				<div>
					<div class="text-sm font-medium text-neutral-300">Hacer público</div>
					<div class="text-xs text-neutral-500">Cualquiera podrá ver este archivo</div>
				</div>
			</div>
		</div>

		{#if error}
			<div class="p-3 rounded-lg bg-red-500/10 border border-red-500/30 text-sm text-red-400">
				{error}
			</div>
		{/if}

		<div class="flex justify-end gap-3 pt-4 border-t border-neutral-800">
			<button
				type="button"
				onclick={clearForm}
				disabled={saving}
				class="px-4 py-2 rounded-lg text-sm font-medium text-neutral-400 hover:text-neutral-200 hover:bg-neutral-800 cursor-pointer transition-colors disabled:opacity-50"
			>
				Limpiar
			</button>

			<button
				type="submit"
				disabled={saving}
				class="px-6 py-2 rounded-lg text-sm font-medium bg-amber-500 hover:bg-amber-400 text-neutral-950 cursor-pointer transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
			>
				{#if saving}
					Subiendo...
				{:else}
					Guardar
				{/if}
			</button>
		</div>
	</form>
</div>
