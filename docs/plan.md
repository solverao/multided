# Plan de adaptación: media-index → multided

## Completado

### Fase 1 — Infraestructura base
- [x] Dependencias: walkdir, rayon, image, lofty, zip, sevenz-rust, kamadak-exif, notify, tokio
- [x] Parsers: image (EXIF+dHash), audio (lofty), video (ffprobe), print3d (STL/OBJ/3MF)
- [x] Migraciones DB: meta_image, meta_audio, meta_video, meta_3d, indexed_paths, mtime en archive_blobs

### Fase 2 — Escaneo de directorios
- [x] scanner.rs: collect_files() recursivo/no-recursivo, process_file() hash+metadata
- [x] indexer.rs: inserta blobs, archives y metadata con dedup
- [x] Comandos: scan_directory, get_scan_status, cancel_scan
- [x] Página /scan con progreso, stats, y selector de categoría

### Fase 3 — Comprimidos
- [x] archive.rs: ZIP (listar + extraer), 7z/RAR (stubs — listado parcial)
- [x] Integrado en pipeline de escaneo

### Fase 4 — Thumbnails
- [x] thumbs.rs: imagen (image crate), video (ffmpeg), 3D (stl-thumb)
- [x] Comandos: generate_thumbnails, get_thumbnail_path, read_thumbnail_base64
- [x] Página /thumbnails
- [x] ArchiveCard muestra thumbnails vía base64

### Fase 5 — Similitud perceptual
- [x] similar.rs: dHash + Union-Find para imágenes, título+artista para audio
- [x] Comandos: find_similar_images, find_similar_audio
- [x] Página /duplicates con pestañas y acciones de borrado

### Fase 6 — Watch mode + Verificación
- [x] watch: notify crate + tokio::select, debounce configurable
- [x] verify: re-hashea blobs, detecta missing/modified/ok
- [x] Comandos: watch_directory, stop_watching, verify_integrity
- [x] UI /verify y /watch

### Fase 7 — CRUD y organización
- [x] update_archive — editar nombre, descripción, autor, status, versión
- [x] delete_archive — soft-delete
- [x] toggle_favorite, get_favorites, check_favorite — favoritos
- [x] get_tags, create_tag, delete_tag, assign_tag, unassign_tag, get_archives_by_tag — tags
- [x] get_collections, create_collection, delete_collection, add_to_collection, remove_from_collection, get_collection_items — colecciones
- [x] Páginas: /archive/favorites, /archive/tags, /archive/collections
- [x] Página de detalle /archive/[id] con metadata completo, edición inline, favoritos, status chips

### Fase 8 — Search, stats y dashboard
- [x] search — búsqueda texto en nombre/descripción/autor/slug con LIKE
- [x] get_stats — stats globales: total archivos, blobs, tamaño, desglose por tipo, favoritos/tags/colecciones, recientes
- [x] Dashboard en / con stats, gráfico de tipos, accesos rápidos

---

## Pendiente (solo baja prioridad)

### Backend

| Tarea | Prioridad |
|---|---|
| Completar 7z/RAR en archive.rs (iterar entradas, extraer contenido) | Baja |
| Metadata de audio/video/3D dentro de comprimidos (requiere parsers para bytes) | Baja |
| Entidad "tools" separada con su propio modelo y comandos | Baja |
| Comando `export` (JSON/CSV) | Baja |
| Comandos `empty`, `broken`, `clean`, `clear`, `doctor` | Baja |
| Índice FTS5 en SQLite para búsqueda texto completo avanzada | Baja |

### Frontend

| Tarea | Prioridad |
|---|---|
| Implementar /tools/new, /tools/favorites, /tools/tags, /tools/collections | Baja |
| Vista previa de archivos (visor de imágenes, reproductor audio/video) | Baja |
| Página de settings completa (paths, defaults, info DB) | Baja |
| Acciones de borrado masivo avanzado en /duplicates (modo agresivo, --keep, etc.) | Baja |

### Infraestructura

| Tarea | Prioridad |
|---|---|
| Tests del backend (parsers, scanner, indexer) | Baja |
| Manejo de errores más granular (errores de parse no bloquean el scan) | Baja |
