//! 审计日志(SDD §21 / §25.10 AUDIT)。
//! SQLite audit_events = 查询索引 + hash chain(AUDIT-6);可选 .shelf/audit.jsonl append 证据日志(AUDIT-2)。
//! hash 链:audit_hash = sha256(prev_hash + canonical_event_json),使 jsonl 防静默改写。

use crate::auth::{new_id, now_secs, sha256_hex};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::json;

/// 由 db_path 推 .shelf 目录(audit.jsonl 落此);内存库返回 None。
pub fn dir_for(db_path: &str) -> Option<std::path::PathBuf> {
    if db_path == ":memory:" || db_path.is_empty() {
        return None;
    }
    std::path::Path::new(db_path).parent().map(|p| p.to_path_buf())
}

pub struct Event<'a> {
    pub event_type: &'a str,
    pub actor_id: Option<&'a str>,
    pub target_type: Option<&'a str>,
    pub target_id: Option<&'a str>,
    pub result: &'a str, // ok | denied | fail
    pub metadata: serde_json::Value,
}

/// 记一条审计:先取上一条 hash → 算本条 hash → 写 SQLite(+ 可选 JSONL append)。
pub fn record(conn: &Connection, jsonl_dir: Option<&std::path::Path>, e: &Event) {
    let (prev_seq, prev_hash): (i64, String) = conn
        .query_row("SELECT seq, audit_hash FROM audit_events ORDER BY seq DESC LIMIT 1", [], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()
        .unwrap_or(None)
        .unwrap_or((0, "GENESIS".to_string()));
    let seq = prev_seq + 1;
    let created = now_secs().to_string();
    let canonical = json!({
        "seq": seq,
        "event_type": e.event_type,
        "actor_id": e.actor_id,
        "target_type": e.target_type,
        "target_id": e.target_id,
        "result": e.result,
        "metadata": e.metadata,
        "created_at": created,
    })
    .to_string();
    let audit_hash = sha256_hex(&format!("{prev_hash}{canonical}"));
    let id = new_id("aud");

    // AUDIT-3:先 JSONL(证据)再 SQLite(索引)
    if let Some(dir) = jsonl_dir {
        if dir.exists() {
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("audit.jsonl")) {
                let line = json!({ "id": id, "hash": audit_hash, "event": canonical }).to_string();
                let _ = writeln!(f, "{line}");
                let _ = f.sync_all();
            }
        }
    }

    let _ = conn.execute(
        "INSERT INTO audit_events(id, seq, event_type, actor_id, target_type, target_id, result, metadata_json, prev_hash, audit_hash, created_at)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
        params![id, seq, e.event_type, e.actor_id, e.target_type, e.target_id, e.result, e.metadata.to_string(), prev_hash, audit_hash, created],
    );
}

/// 校验 hash 链完整性(AUDIT-5/6):任一断裂返回 Err(seq)。
pub fn verify_chain(conn: &Connection) -> Result<i64, i64> {
    let mut stmt = conn
        .prepare("SELECT seq, event_type, actor_id, target_type, target_id, result, metadata_json, prev_hash, audit_hash, created_at FROM audit_events ORDER BY seq ASC")
        .unwrap();
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, String>(7)?,
                r.get::<_, String>(8)?,
                r.get::<_, String>(9)?,
            ))
        })
        .unwrap();
    let mut prev = "GENESIS".to_string();
    let mut n = 0i64;
    for row in rows.flatten() {
        let (seq, et, actor, tt, tid, res, meta, prev_hash, audit_hash, created) = row;
        if prev_hash != prev {
            return Err(seq);
        }
        let canonical = json!({
            "seq": seq, "event_type": et, "actor_id": actor, "target_type": tt,
            "target_id": tid, "result": res, "metadata": serde_json::from_str::<serde_json::Value>(&meta).unwrap_or(json!({})),
            "created_at": created,
        })
        .to_string();
        if sha256_hex(&format!("{prev}{canonical}")) != audit_hash {
            return Err(seq);
        }
        prev = audit_hash;
        n += 1;
    }
    Ok(n)
}
