//! SQLite:principals / invites / auth_challenges(SDD §6 + §25.16 SCHEMA 的鉴权子集)。

use rusqlite::Connection;

pub fn open(path: &str) -> Result<Connection, String> {
    if let Some(dir) = std::path::Path::new(path).parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
    }
    let conn = Connection::open(path).map_err(|e| e.to_string())?;
    init(&conn)?;
    Ok(conn)
}

pub fn open_memory() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    init(&conn).unwrap();
    conn
}

pub fn init(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        r#"
        PRAGMA foreign_keys = ON;

        CREATE TABLE IF NOT EXISTS principals(
          id TEXT PRIMARY KEY,
          provider TEXT NOT NULL DEFAULT 'email',
          subject TEXT NOT NULL,
          email TEXT NOT NULL,
          password_hash TEXT,
          password_set_at TEXT,
          display_name TEXT,
          role TEXT NOT NULL DEFAULT 'reviewer',
          auth_version INTEGER NOT NULL DEFAULT 1,
          status TEXT NOT NULL DEFAULT 'active',
          created_at TEXT NOT NULL,
          CHECK(provider IN ('email')),
          CHECK(role IN ('reviewer','admin')),
          CHECK(status IN ('active','revoked'))
        );
        CREATE UNIQUE INDEX IF NOT EXISTS ux_principals_email ON principals(email);

        CREATE TABLE IF NOT EXISTS invites(
          id TEXT PRIMARY KEY,
          token_hash TEXT NOT NULL UNIQUE,
          role TEXT NOT NULL DEFAULT 'reviewer',
          email TEXT,
          expires_at TEXT NOT NULL,
          consumed_at TEXT,
          consumed_by TEXT,
          revoked_at TEXT,
          created_by TEXT NOT NULL DEFAULT 'system',
          created_at TEXT NOT NULL,
          CHECK(role IN ('reviewer','admin'))
        );

        CREATE TABLE IF NOT EXISTS auth_challenges(
          id TEXT PRIMARY KEY,
          invite_id TEXT,
          email TEXT NOT NULL,
          token_hash TEXT NOT NULL UNIQUE,
          purpose TEXT NOT NULL,
          expires_at TEXT NOT NULL,
          consumed_at TEXT,
          created_at TEXT NOT NULL,
          CHECK(purpose IN ('register','reset'))
        );
        CREATE INDEX IF NOT EXISTS ix_ac_email ON auth_challenges(email);

        CREATE TABLE IF NOT EXISTS folders(
          id TEXT PRIMARY KEY,
          parent_id TEXT,
          name TEXT NOT NULL,
          sort_order INTEGER NOT NULL DEFAULT 0,
          revision INTEGER NOT NULL DEFAULT 1,
          status TEXT NOT NULL DEFAULT 'active',
          created_at TEXT NOT NULL,
          updated_at TEXT NOT NULL,
          deleted_at TEXT,
          CHECK(status IN ('active','deleted'))
        );
        CREATE INDEX IF NOT EXISTS ix_folders_parent ON folders(parent_id);

        CREATE TABLE IF NOT EXISTS nodes(
          id TEXT PRIMARY KEY,
          folder_id TEXT NOT NULL,
          name TEXT NOT NULL,
          current_version_id TEXT,
          visibility TEXT NOT NULL DEFAULT 'private',
          visibility_version INTEGER NOT NULL DEFAULT 1,
          public_slug TEXT UNIQUE,
          public_mode TEXT NOT NULL DEFAULT 'none',
          allow_download INTEGER,                 -- NULL=沿用默认;0/1=per-node 覆盖(DOWNLOAD-4)
          status TEXT NOT NULL DEFAULT 'active',
          revision INTEGER NOT NULL DEFAULT 1,
          pub_version_id TEXT,
          pub_blob_sha TEXT,
          pub_by TEXT,
          pub_at TEXT,
          created_at TEXT NOT NULL,
          updated_at TEXT NOT NULL,
          deleted_at TEXT,
          CHECK(visibility IN ('private','public')),
          CHECK(public_mode IN ('none','pinned','latest')),
          CHECK(status IN ('active','deleted'))
        );
        CREATE INDEX IF NOT EXISTS ix_nodes_folder ON nodes(folder_id);

        CREATE TABLE IF NOT EXISTS versions(
          id TEXT PRIMARY KEY,
          node_id TEXT NOT NULL,
          blob_sha TEXT NOT NULL,
          preview_sha TEXT,
          preview_mime TEXT,
          mime TEXT NOT NULL,
          normalized_type TEXT NOT NULL,
          size_bytes INTEGER NOT NULL,
          preview_status TEXT NOT NULL,
          created_by TEXT,
          created_at TEXT NOT NULL,
          CHECK(preview_status IN ('pending','converting','ready','failed','unsafe','unsupported','download_only'))
        );
        CREATE INDEX IF NOT EXISTS ix_versions_node ON versions(node_id);

        CREATE TABLE IF NOT EXISTS audit_events(
          id TEXT PRIMARY KEY,
          seq INTEGER NOT NULL,
          event_type TEXT NOT NULL,
          actor_id TEXT,
          target_type TEXT,
          target_id TEXT,
          result TEXT NOT NULL,
          metadata_json TEXT NOT NULL DEFAULT '{}',
          prev_hash TEXT NOT NULL,
          audit_hash TEXT NOT NULL,
          created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_audit_created ON audit_events(created_at);
        CREATE INDEX IF NOT EXISTS ix_audit_target ON audit_events(target_id);
        "#,
    )
    .map_err(|e| e.to_string())
}
