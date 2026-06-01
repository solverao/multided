use rusqlite::{params, Connection};
use std::path::Path;
use std::sync::Mutex;

pub struct Database(pub Mutex<Connection>);

impl Database {
    pub fn init(db_path: &Path) -> Result<Self, String> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create db directory: {e}"))?;
        }

        let conn = Connection::open(db_path)
            .map_err(|e| format!("Failed to open database: {e}"))?;

        conn.execute_batch("PRAGMA journal_mode=WAL;")
            .map_err(|e| format!("Failed to set WAL: {e}"))?;
        conn.execute_batch("PRAGMA foreign_keys=ON;")
            .map_err(|e| format!("Failed to enable foreign keys: {e}"))?;

    conn.execute_batch(SCHEMA)
        .map_err(|e| format!("Failed to run schema: {e}"))?;

    migrate(&conn)?;

    seed(&conn)?;

        Ok(Database(Mutex::new(conn)))
    }
}

fn migrate(conn: &Connection) -> Result<(), String> {
    let has_mtime: bool = conn
        .prepare("SELECT mtime FROM archive_blobs LIMIT 0")
        .is_ok();

    if !has_mtime {
        conn.execute_batch(
            "ALTER TABLE archive_blobs ADD COLUMN mtime INTEGER;",
        )
        .map_err(|e| format!("Migration mtime error: {e}"))?;
    }

    conn.execute_batch(MIGRATIONS)
        .map_err(|e| format!("Migration error: {e}"))?;

    Ok(())
}

fn seed(conn: &Connection) -> Result<(), String> {
    conn.execute(
        "INSERT OR IGNORE INTO users (name, email) VALUES (?1, ?2)",
        params!["Administrador", "solvol@tauri.local"],
    )
    .map_err(|e| format!("Seed user error: {e}"))?;

    let categories: &[CategorySeed] = &[
        CategorySeed { name: "3D", slug: "3d", icon: "cube", description: "Biblioteca centralizada de archivos 3D físicos y virtuales.", parent: None },
        CategorySeed { name: "Escultura y Arte", slug: "escultura-y-arte", icon: "swatch", description: "Fines estéticos, decorativos o de exhibición.", parent: Some("3D") },
        CategorySeed { name: "Ingeniería y Función", slug: "ingenieria-y-funcion", icon: "wrench", description: "Modelos con propósito utilitario o mecánico.", parent: Some("3D") },
        CategorySeed { name: "Componentes de Juego", slug: "componentes-de-juego", icon: "puzzle-piece", description: "Assets optimizados para motores (Godot, etc.).", parent: Some("3D") },

        CategorySeed { name: "Video", slug: "video", icon: "film", description: "Contenido audiovisual organizado por formato.", parent: None },
        CategorySeed { name: "Largometraje", slug: "largometraje", icon: "film", description: "Películas, Documentales largos, Conciertos completos.", parent: Some("Video") },
        CategorySeed { name: "Serie / Show", slug: "serie-show", icon: "tv", description: "Series de TV, Anime, Cursos por episodios, Playlists.", parent: Some("Video") },
        CategorySeed { name: "Contenido Corto", slug: "contenido-corto", icon: "clock", description: "Trailers, Tutoriales rápidos, Cortos animados, Reels.", parent: Some("Video") },

        CategorySeed { name: "Audio", slug: "audio", icon: "musical-note", description: "Música, efectos de sonido y contenido hablado.", parent: None },
        CategorySeed { name: "Pista Individual", slug: "pista-individual", icon: "musical-note", description: "Canciones, SFX, Loops y stems aislados.", parent: Some("Audio") },
        CategorySeed { name: "Colección / Álbum", slug: "coleccion-album", icon: "musical-note", description: "Álbumes, EPs, Discografías o Soundtracks completos.", parent: Some("Audio") },
        CategorySeed { name: "Contenido Hablado", slug: "contenido-hablado", icon: "musical-note", description: "Podcasts, Audiolibros y grabaciones de voz.", parent: Some("Audio") },

        CategorySeed { name: "2D", slug: "2d", icon: "photo", description: "Recursos visuales estáticos bidimensionales.", parent: None },
        CategorySeed { name: "Fotografía", slug: "fotografia", icon: "camera", description: "Capturas del mundo real (Raster/RAW).", parent: Some("2D") },
        CategorySeed { name: "Ilustración Digital", slug: "ilustracion-digital", icon: "pencil-square", description: "Dibujo, pintura digital, fan art y vectores.", parent: Some("2D") },
        CategorySeed { name: "Texturas y Materiales", slug: "texturas-y-materiales", icon: "photo", description: "Assets para renderizado (PBR, Seamless, Matcaps).", parent: Some("2D") },
        CategorySeed { name: "Recursos Técnicos", slug: "recursos-tecnicos", icon: "photo", description: "Blueprints, UI Kits, y hojas de referencia.", parent: Some("2D") },

        CategorySeed { name: "Software y Código", slug: "software-y-codigo", icon: "command-line", description: "Aplicaciones, scripts, plugins y utilidades digitales.", parent: None },
        CategorySeed { name: "Aplicaciones", slug: "aplicaciones", icon: "window", description: "Binarios e instaladores (Desktop, Mobile, CLI).", parent: Some("Software y Código") },
        CategorySeed { name: "Plugins y Addons", slug: "plugins-y-addons", icon: "wrench-screwdriver", description: "Extensiones que requieren un software host.", parent: Some("Software y Código") },
        CategorySeed { name: "Scripts y Automatización", slug: "scripts-y-automatizacion", icon: "code-bracket", description: "Código fuente ejecutable (Python, Bash, PHP, JS).", parent: Some("Software y Código") },
        CategorySeed { name: "Sistemas y Firmware", slug: "sistemas-y-firmware", icon: "server-stack", description: "ISOs, Drivers, y software de bajo nivel.", parent: Some("Software y Código") },

        CategorySeed { name: "Documentos", slug: "documentos", icon: "document-text", description: "Archivos de lectura, documentación, plantillas y formularios.", parent: None },
        CategorySeed { name: "Publicación Literaria", slug: "publicacion-literaria", icon: "book-open", description: "Libros, Cómics, Manga, Revistas y Novelas.", parent: Some("Documentos") },
        CategorySeed { name: "Académico / Técnico", slug: "academico-tecnico", icon: "academic-cap", description: "Papers, Tesis, Manuales y Guías.", parent: Some("Documentos") },
        CategorySeed { name: "Plantillas y Formas", slug: "plantillas-y-formas", icon: "document-duplicate", description: "CVs, Facturas, Contratos y Presentaciones base.", parent: Some("Documentos") },
        CategorySeed { name: "Planos y Diagramas", slug: "planos-y-diagramas", icon: "cube-transparent", description: "Esquemáticos de electrónica, arquitectura o mecánica.", parent: Some("Documentos") },
    ];

    for cat in categories {
        conn.execute(
            "INSERT OR IGNORE INTO categories (name, slug, icon, description) VALUES (?1, ?2, ?3, ?4)",
            params![cat.name, cat.slug, cat.icon, cat.description],
        )
        .map_err(|e| format!("Seed category '{}' error: {e}", cat.name))?;
    }

    for cat in categories {
        if let Some(parent_name) = cat.parent {
            conn.execute(
                "UPDATE OR IGNORE categories SET parent_id = (SELECT id FROM categories WHERE name = ?1) WHERE name = ?2",
                params![parent_name, cat.name],
            )
            .map_err(|e| format!("Seed parent for '{}' error: {e}", cat.name))?;
        }
    }

    Ok(())
}

struct CategorySeed {
    name: &'static str,
    slug: &'static str,
    icon: &'static str,
    description: &'static str,
    parent: Option<&'static str>,
}

const SCHEMA: &str = "
-- ─── Users ──────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS users (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    name            TEXT NOT NULL,
    email           TEXT NOT NULL UNIQUE,
    avatar_url      TEXT,
    is_active       INTEGER NOT NULL DEFAULT 1,
    created_at      TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at      TEXT NOT NULL DEFAULT (datetime('now')),
    deleted_at      TEXT
);
CREATE INDEX IF NOT EXISTS idx_users_email ON users(email);

-- ─── Categories (jerárquicas) ───────────────────────────
CREATE TABLE IF NOT EXISTS categories (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    name            TEXT NOT NULL UNIQUE,
    icon            TEXT,
    slug            TEXT NOT NULL UNIQUE,
    parent_id       INTEGER REFERENCES categories(id) ON DELETE SET NULL,
    sort_order      INTEGER NOT NULL DEFAULT 0,
    is_active       INTEGER NOT NULL DEFAULT 1,
    description     TEXT,
    created_at      TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at      TEXT NOT NULL DEFAULT (datetime('now')),
    deleted_at      TEXT
);
CREATE INDEX IF NOT EXISTS idx_categories_parent ON categories(parent_id);
CREATE INDEX IF NOT EXISTS idx_categories_slug ON categories(slug);

-- ─── Archive Blobs (archivo binario físico) ─────────────
CREATE TABLE IF NOT EXISTS archive_blobs (
    id                  INTEGER PRIMARY KEY AUTOINCREMENT,
    checksum            TEXT NOT NULL UNIQUE,
    partial_checksum    TEXT,
    size                INTEGER NOT NULL,
    disk                TEXT NOT NULL DEFAULT 'local',
    path                TEXT NOT NULL,
    mime_type           TEXT,
    extension           TEXT,
    original_name       TEXT,
    width               INTEGER,
    height              INTEGER,
    duration            INTEGER,
    created_at          TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at          TEXT NOT NULL DEFAULT (datetime('now')),
    deleted_at          TEXT
);
CREATE INDEX IF NOT EXISTS idx_blobs_checksum_size ON archive_blobs(checksum, size);
CREATE INDEX IF NOT EXISTS idx_blobs_mime_ext ON archive_blobs(mime_type, extension);
CREATE INDEX IF NOT EXISTS idx_blobs_size_created ON archive_blobs(size, created_at);
CREATE INDEX IF NOT EXISTS idx_blobs_partial ON archive_blobs(partial_checksum);

-- ─── Archives (archivo lógico con metadatos) ────────────
CREATE TABLE IF NOT EXISTS archives (
    id                  INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id             INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    category_id         INTEGER REFERENCES categories(id) ON DELETE SET NULL,
    parent_id           INTEGER REFERENCES archives(id) ON DELETE SET NULL,
    archive_blob_id     INTEGER REFERENCES archive_blobs(id) ON DELETE SET NULL,
    type                TEXT NOT NULL CHECK(type IN ('modelo_3d','video','audio','imagen','software','documento','otro')),
    slug                TEXT NOT NULL,
    name                TEXT NOT NULL,
    description         TEXT,
    meta_data           TEXT,
    author              TEXT,
    content_created_at  TEXT,
    version             TEXT NOT NULL DEFAULT '1.0',
    is_public           INTEGER NOT NULL DEFAULT 0,
    is_featured         INTEGER NOT NULL DEFAULT 0,
    status              TEXT NOT NULL DEFAULT 'draft' CHECK(status IN ('draft','published','archived')),
    views_count         INTEGER NOT NULL DEFAULT 0,
    downloads_count     INTEGER NOT NULL DEFAULT 0,
    likes_count         INTEGER NOT NULL DEFAULT 0,
    published_at        TEXT,
    archived_at         TEXT,
    created_at          TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at          TEXT NOT NULL DEFAULT (datetime('now')),
    deleted_at          TEXT,
    UNIQUE(user_id, slug)
);
CREATE INDEX IF NOT EXISTS idx_archives_parent_type_status ON archives(parent_id, type, status);
CREATE INDEX IF NOT EXISTS idx_archives_public_status_featured ON archives(is_public, status, is_featured);
CREATE INDEX IF NOT EXISTS idx_archives_user_status ON archives(user_id, status);
CREATE INDEX IF NOT EXISTS idx_archives_category_type_status ON archives(category_id, type, status);
CREATE INDEX IF NOT EXISTS idx_archives_created_status ON archives(created_at, status);

-- ─── Favorites ──────────────────────────────────────────
CREATE TABLE IF NOT EXISTS favorites (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    item_id     INTEGER NOT NULL REFERENCES archives(id) ON DELETE CASCADE,
    created_at  TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE(item_id)
);

-- ─── Tags ───────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS tags (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    context     TEXT NOT NULL CHECK(context IN ('archivos', 'tools')),
    name        TEXT NOT NULL,
    color       TEXT,
    UNIQUE(context, name)
);
CREATE INDEX IF NOT EXISTS idx_tags_context ON tags(context);

-- ─── Item Tags (pivote) ─────────────────────────────────
CREATE TABLE IF NOT EXISTS item_tags (
    item_id     INTEGER NOT NULL REFERENCES archives(id) ON DELETE CASCADE,
    tag_id      INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (item_id, tag_id)
);

-- ─── Collections ────────────────────────────────────────
CREATE TABLE IF NOT EXISTS collections (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    context     TEXT NOT NULL CHECK(context IN ('archivos', 'tools')),
    name        TEXT NOT NULL,
    description TEXT,
    created_at  TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at  TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE(context, name)
);
CREATE INDEX IF NOT EXISTS idx_collections_context ON collections(context);

-- ─── Collection Items (pivote) ───────────────────────────
CREATE TABLE IF NOT EXISTS collection_items (
    collection_id INTEGER NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
    item_id       INTEGER NOT NULL REFERENCES archives(id) ON DELETE CASCADE,
    added_at      TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (collection_id, item_id)
);
";

const MIGRATIONS: &str = "
CREATE TABLE IF NOT EXISTS meta_image (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    blob_id INTEGER NOT NULL REFERENCES archive_blobs(id) ON DELETE CASCADE,
    width INTEGER,
    height INTEGER,
    phash TEXT,
    exif_make TEXT,
    exif_model TEXT,
    exif_iso INTEGER,
    exif_aperture REAL,
    exif_shutter TEXT,
    exif_focal REAL,
    color_space TEXT
);
CREATE INDEX IF NOT EXISTS idx_meta_image_blob ON meta_image(blob_id);
CREATE INDEX IF NOT EXISTS idx_meta_image_phash ON meta_image(phash);

CREATE TABLE IF NOT EXISTS meta_audio (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    blob_id INTEGER NOT NULL REFERENCES archive_blobs(id) ON DELETE CASCADE,
    title TEXT,
    artist TEXT,
    album TEXT,
    duration_secs REAL,
    bitrate_kbps INTEGER,
    sample_rate INTEGER,
    channels INTEGER,
    codec TEXT
);
CREATE INDEX IF NOT EXISTS idx_meta_audio_blob ON meta_audio(blob_id);
CREATE INDEX IF NOT EXISTS idx_meta_audio_artist_title ON meta_audio(artist, title);

CREATE TABLE IF NOT EXISTS meta_video (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    blob_id INTEGER NOT NULL REFERENCES archive_blobs(id) ON DELETE CASCADE,
    duration_secs REAL,
    width INTEGER,
    height INTEGER,
    codec_video TEXT,
    codec_audio TEXT,
    fps REAL
);
CREATE INDEX IF NOT EXISTS idx_meta_video_blob ON meta_video(blob_id);

CREATE TABLE IF NOT EXISTS meta_3d (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    blob_id INTEGER NOT NULL REFERENCES archive_blobs(id) ON DELETE CASCADE,
    triangles INTEGER,
    vertices INTEGER,
    volume_mm3 REAL,
    surface_area_mm2 REAL,
    width_mm REAL,
    height_mm REAL,
    depth_mm REAL
);
CREATE INDEX IF NOT EXISTS idx_meta_3d_blob ON meta_3d(blob_id);

CREATE TABLE IF NOT EXISTS indexed_paths (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    path TEXT NOT NULL UNIQUE,
    last_scan_at TEXT NOT NULL DEFAULT (datetime('now')),
    file_count INTEGER NOT NULL DEFAULT 0,
    dir_count INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_indexed_paths_path ON indexed_paths(path);
";
