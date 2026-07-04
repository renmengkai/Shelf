//! 审计哈希链测试(AUDIT-6)+ 关键动作写审计。

use shelf_server::audit::{self, Event};
use shelf_server::catalog::{self, Actor};
use shelf_server::config::Config;
use shelf_server::content_store::ContentStore;
use shelf_server::db;
use base64::Engine;
use serde_json::Value;

fn memcfg() -> Config {
    Config::from_parts("[app]\ndb_path=':memory:'\n[mail]\ntransport='console'\n", |_| None).unwrap()
}

#[test]
fn hash_chain_detects_tampering() {
    let conn = db::open_memory();
    for i in 0..3 {
        audit::record(&conn, None, &Event { event_type: "test", actor_id: Some("a"), target_type: Some("t"), target_id: Some(&format!("id{i}")), result: "ok", metadata: Value::Null });
    }
    assert_eq!(audit::verify_chain(&conn), Ok(3));

    // 篡改第 2 条 → 链断裂
    conn.execute("UPDATE audit_events SET result='tampered' WHERE seq=2", []).unwrap();
    assert_eq!(audit::verify_chain(&conn), Err(2));
}

#[test]
fn key_actions_write_audit() {
    let conn = db::open_memory();
    let cfg = memcfg();
    let dir = std::env::temp_dir().join(format!("audit-test-{}", std::process::id()));
    let store = ContentStore::new(&dir).unwrap();
    conn.execute("INSERT INTO folders(id,parent_id,name,created_at,updated_at) VALUES('f_root',NULL,'全部','0','0')", []).unwrap();
    let admin = Actor { principal_id: Some("prc_admin".into()), authed: true, admin: true, auth_version: 1, open: false, email: Some("a@x.com".into()) };
    let b64 = base64::engine::general_purpose::STANDARD.encode(b"# hi");
    let id = catalog::create_node(&conn, &cfg, &store, &admin, "f_root", "a.md", &b64).body["id"].as_str().unwrap().to_string();

    catalog::publish(&conn, &cfg, &admin, &id, "pinned");
    catalog::download(&conn, &cfg, &store, &admin, &id);
    catalog::delete_node(&conn, &cfg, &admin, &id);

    let events: Vec<String> = {
        let mut stmt = conn.prepare("SELECT event_type FROM audit_events ORDER BY seq").unwrap();
        stmt.query_map([], |r| r.get::<_, String>(0)).unwrap().flatten().collect()
    };
    assert!(events.contains(&"node.publish".to_string()));
    assert!(events.contains(&"node.download".to_string()));
    assert!(events.contains(&"node.delete".to_string()));
    // 链完整
    assert!(audit::verify_chain(&conn).is_ok());
    let _ = std::fs::remove_dir_all(&dir);
}
