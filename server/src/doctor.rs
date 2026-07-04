//! doctor 可执行验收(SDD §20)。routes 用临时库真实驱动 §9 矩阵逐格断言,而非打印配置。

use crate::catalog::{self, Actor};
use crate::config::Config;
use crate::content_store::ContentStore;
use crate::{auth, db};
use base64::Engine;
use rusqlite::{params, Connection};

pub fn run(cfg: &Config, which: &str) -> i32 {
    match which {
        "config" => config(cfg),
        "routes" => routes(cfg),
        "storage" => storage(cfg),
        _ => {
            eprintln!("用法: shelf doctor <config|routes|storage>");
            2
        }
    }
}

fn ok(label: &str) {
    println!("  ✓ {label}");
}
fn bad(label: &str, got: u16, want: &str) -> bool {
    println!("  ✗ {label}: 得到 {got},期望 {want}");
    true
}

fn config(cfg: &Config) -> i32 {
    println!("doctor config:");
    let mut fail = false;
    match cfg.validate() {
        Ok(_) => ok(&format!("transport={} 凭据齐备", cfg.mail.transport)),
        Err(e) => {
            println!("  ✗ {e}");
            fail = true;
        }
    }
    if cfg.signing_key.starts_with("dev-insecure") {
        println!("  ⚠ SHELF_SIGNING_KEY 未设置(用 dev 兜底);生产必须显式设置");
    } else {
        ok("SHELF_SIGNING_KEY 已设置");
    }
    if fail { 1 } else { 0 }
}

fn actor(authed: bool, admin: bool, pid: Option<&str>, av: i64) -> Actor {
    Actor { principal_id: pid.map(|s| s.to_string()), authed, admin, auth_version: av, open: false, email: Some("x@x.com".into()) }
}

fn seed_principal(conn: &Connection, id: &str, role: &str) {
    conn.execute(
        "INSERT INTO principals(id, provider, subject, email, role, auth_version, status, created_at)
         VALUES(?1,'email',?2,?2,?3,1,'active','0')",
        params![id, format!("{id}@x.com"), role],
    )
    .unwrap();
}

fn routes(cfg: &Config) -> i32 {
    println!("doctor routes(§9 矩阵逐格,真实调用 handler):");
    let conn = db::open_memory();
    let dir = std::env::temp_dir().join(format!("shelf-doctor-{}", std::process::id()));
    let store = ContentStore::new(&dir).unwrap();

    // 种子:文件夹 + admin/reviewer principal + 一个文本节点
    conn.execute("INSERT INTO folders(id,parent_id,name,created_at,updated_at) VALUES('f_root',NULL,'全部','0','0')", []).unwrap();
    seed_principal(&conn, "prc_admin", "admin");
    seed_principal(&conn, "prc_rev", "reviewer");
    let anon = actor(false, false, None, 0);
    let admin = actor(true, true, Some("prc_admin"), 1);
    let reviewer = actor(true, false, Some("prc_rev"), 1);

    let b64 = base64::engine::general_purpose::STANDARD.encode(b"# hello\ndoctor sample");
    let created = catalog::create_node(&conn, cfg, &store, &admin, "f_root", "doc.md", &b64);
    let node_id = created.body["id"].as_str().unwrap_or("").to_string();

    let mut fail = false;
    let mut check = |label: &str, got: u16, want: u16| {
        if got == want {
            ok(&format!("{label} → {got}"));
        } else {
            fail |= bad(label, got, &want.to_string());
        }
    };

    // GET /api/tree
    check("GET /api/tree [anon]", catalog::tree(&conn, cfg, &anon).status, 401);
    check("GET /api/tree [reviewer]", catalog::tree(&conn, cfg, &reviewer).status, 200);
    check("GET /api/tree [admin]", catalog::tree(&conn, cfg, &admin).status, 200);
    // GET /api/nodes/{id}
    check("GET /api/nodes/{id} [anon]", catalog::get_node_api(&conn, cfg, &anon, &node_id).status, 401);
    check("GET /api/nodes/{id} [reviewer]", catalog::get_node_api(&conn, cfg, &reviewer, &node_id).status, 200);
    // POST /api/nodes
    check("POST /api/nodes [reviewer]", catalog::create_node(&conn, cfg, &store, &reviewer, "f_root", "x.txt", &b64).status, 403);
    check("POST /api/nodes [admin]", catalog::create_node(&conn, cfg, &store, &admin, "f_root", "x.txt", &b64).status, 200);
    // download 默认策略
    check("GET download [reviewer 默认]", catalog::download(&conn, cfg, &store, &reviewer, &node_id).status, 403);
    check("GET download [admin 默认]", catalog::download(&conn, cfg, &store, &admin, &node_id).status, 200);
    // publish / unpublish
    check("POST publish [reviewer]", catalog::publish(&conn, cfg, &reviewer, &node_id, "pinned").status, 403);
    check("POST publish [admin]", catalog::publish(&conn, cfg, &admin, &node_id, "pinned").status, 200);
    // /p/{slug} 有效 → 200
    let slug: String = conn.query_row("SELECT public_slug FROM nodes WHERE id=?1", params![node_id], |r| r.get(0)).unwrap();
    check("GET /p/{slug} [已发布]", catalog::public_shell(&conn, cfg, &store, &slug).status, 200);
    // unpublish → /p 404(旧链接失效)
    check("POST unpublish [admin]", catalog::unpublish(&conn, cfg, &admin, &node_id).status, 200);
    check("GET /p/{slug} [撤销后]", catalog::public_shell(&conn, cfg, &store, &slug).status, 404);
    // DELETE
    check("DELETE node [reviewer]", catalog::delete_node(&conn, cfg, &reviewer, &node_id).status, 403);
    check("DELETE node [admin]", catalog::delete_node(&conn, cfg, &admin, &node_id).status, 200);
    // sbx 坏 token
    check("GET /sbx/preview [坏 token]", catalog::sbx_preview(&conn, cfg, &store, "bad.token").status, 403);

    let _ = std::fs::remove_dir_all(&dir);
    if fail {
        println!("doctor routes: 有失败项");
        1
    } else {
        println!("doctor routes: 全部通过 ✓");
        0
    }
}

fn storage(cfg: &Config) -> i32 {
    println!("doctor storage(blobs/previews 完整性):");
    let conn = match db::open(&cfg.db_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("  ✗ 打开库失败: {e}");
            return 1;
        }
    };
    let root = std::path::Path::new(&cfg.db_path).parent().unwrap_or(std::path::Path::new(".shelf"));
    let store = match ContentStore::new(root) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("  ✗ 内容库: {e}");
            return 1;
        }
    };
    let mut stmt = conn.prepare("SELECT id, blob_sha, preview_sha FROM versions").unwrap();
    let rows: Vec<(String, String, Option<String>)> =
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap().flatten().collect();
    let mut fail = false;
    let mut n = 0;
    for (vid, blob, preview) in &rows {
        n += 1;
        if !store.has_blob(blob) {
            println!("  ✗ version {vid}: 缺 blob {blob}");
            fail = true;
        }
        if let Some(p) = preview {
            if store.read_preview(p).is_none() {
                println!("  ✗ version {vid}: 缺 preview {p}");
                fail = true;
            }
        }
    }
    // 审计哈希链完整性(AUDIT-5/6)
    match crate::audit::verify_chain(&conn) {
        Ok(m) => println!("  ✓ 审计哈希链完整({m} 条)"),
        Err(seq) => {
            println!("  ✗ 审计哈希链在 seq={seq} 断裂(疑似篡改)");
            fail = true;
        }
    }
    let _ = auth::now_secs();
    if fail {
        1
    } else {
        println!("  ✓ {n} 个版本的 blob/preview 均在盘且可读");
        0
    }
}
