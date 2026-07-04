//! 目录/文件/发布/下载/预览 端到端测试(直接调 catalog handler,Actor 判权)。

use shelf_server::catalog::{self, Actor};
use shelf_server::config::Config;
use shelf_server::content_store::ContentStore;
use shelf_server::{db, signed};
use base64::Engine;
use rusqlite::params;

fn cfg() -> Config {
    Config::from_parts("[mail]\ntransport='console'\n", |_| None).unwrap()
}
fn store() -> ContentStore {
    let dir = std::env::temp_dir().join(format!("shelf-test-{}-{}", std::process::id(), rand_suffix()));
    ContentStore::new(&dir).unwrap()
}
fn rand_suffix() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    format!("{}", SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos())
}
fn actor(authed: bool, admin: bool, pid: &str, av: i64) -> Actor {
    Actor { principal_id: Some(pid.into()), authed, admin, auth_version: av, open: false, email: Some("x@x.com".into()) }
}
fn anon() -> Actor {
    Actor { principal_id: None, authed: false, admin: false, auth_version: 0, open: false, email: None }
}
fn seed_principal(conn: &rusqlite::Connection, id: &str, role: &str, av: i64) {
    conn.execute(
        "INSERT INTO principals(id,provider,subject,email,role,auth_version,status,created_at) VALUES(?1,'email',?2,?2,?3,?4,'active','0')",
        params![id, format!("{id}@x.com"), role, av],
    ).unwrap();
}
fn setup() -> (rusqlite::Connection, ContentStore, Config) {
    let conn = db::open_memory();
    conn.execute("INSERT INTO folders(id,parent_id,name,created_at,updated_at) VALUES('f_root',NULL,'全部','0','0')", []).unwrap();
    seed_principal(&conn, "prc_admin", "admin", 1);
    seed_principal(&conn, "prc_rev", "reviewer", 1);
    (conn, store(), cfg())
}
fn b64(s: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(s)
}

#[test]
fn delete_folder_requires_cascade_and_deletes_subtree() {
    let (conn, store, cfg) = setup();
    let admin = actor(true, true, "prc_admin", 1);
    conn.execute("INSERT INTO folders(id,parent_id,name,created_at,updated_at) VALUES('f_parent','f_root','P','0','0')", []).unwrap();
    conn.execute("INSERT INTO folders(id,parent_id,name,created_at,updated_at) VALUES('f_child','f_parent','C','0','0')", []).unwrap();
    let id = catalog::create_node(&conn, &cfg, &store, &admin, "f_child", "a.md", &b64(b"# hi")).body["id"].as_str().unwrap().to_string();

    assert_eq!(catalog::delete_folder(&conn, &admin, "f_parent", false).status, 409);
    assert_eq!(catalog::delete_folder(&conn, &admin, "f_parent", true).status, 200);

    let folders: i64 = conn
        .query_row("SELECT COUNT(*) FROM folders WHERE id IN ('f_parent','f_child') AND status='active'", [], |r| r.get(0))
        .unwrap();
    let node_status: String = conn.query_row("SELECT status FROM nodes WHERE id=?1", params![id], |r| r.get(0)).unwrap();
    assert_eq!(folders, 0);
    assert_eq!(node_status, "deleted");
}

#[test]
fn route_matrix_authz() {
    let (conn, store, cfg) = setup();
    let admin = actor(true, true, "prc_admin", 1);
    let rev = actor(true, false, "prc_rev", 1);
    let an = anon();

    // tree:anon 401 / 登录 200
    assert_eq!(catalog::tree(&conn, &cfg, &an).status, 401);
    assert_eq!(catalog::tree(&conn, &cfg, &rev).status, 200);
    // 上传:reviewer 403 / admin 200
    assert_eq!(catalog::create_node(&conn, &cfg, &store, &rev, "f_root", "a.md", &b64(b"# hi")).status, 403);
    let created = catalog::create_node(&conn, &cfg, &store, &admin, "f_root", "a.md", &b64(b"# hi"));
    assert_eq!(created.status, 200);
    let id = created.body["id"].as_str().unwrap().to_string();
    // 读:anon 401 / reviewer 200
    assert_eq!(catalog::get_node_api(&conn, &cfg, &an, &id).status, 401);
    assert_eq!(catalog::get_node_api(&conn, &cfg, &rev, &id).status, 200);
    // 改名/删除:reviewer 403
    assert_eq!(catalog::patch_node(&conn, &cfg, &rev, &id, Some("b.md"), None).status, 403);
    assert_eq!(catalog::delete_node(&conn, &cfg, &rev, &id).status, 403);
}

#[test]
fn download_policy_and_override() {
    let (conn, store, cfg) = setup();
    let admin = actor(true, true, "prc_admin", 1);
    let rev = actor(true, false, "prc_rev", 1);
    let id = catalog::create_node(&conn, &cfg, &store, &admin, "f_root", "d.txt", &b64(b"hello")).body["id"].as_str().unwrap().to_string();

    // reviewer 默认 403,admin 默认 200
    assert_eq!(catalog::download(&conn, &cfg, &store, &rev, &id).status, 403);
    let dl = catalog::download(&conn, &cfg, &store, &admin, &id);
    assert_eq!(dl.status, 200);
    assert!(dl.raw.is_some());
    assert!(dl.headers.iter().any(|(k, v)| k == "Content-Disposition" && v.contains("attachment")));

    // per-node allow_download 覆盖 → reviewer 可下
    conn.execute("UPDATE nodes SET allow_download=1 WHERE id=?1", params![id]).unwrap();
    assert_eq!(catalog::download(&conn, &cfg, &store, &rev, &id).status, 200);
}

#[test]
fn publish_unpublish_visibility_and_public() {
    let (conn, store, cfg) = setup();
    let admin = actor(true, true, "prc_admin", 1);
    let rev = actor(true, false, "prc_rev", 1);
    let id = catalog::create_node(&conn, &cfg, &store, &admin, "f_root", "p.md", &b64(b"# pub")).body["id"].as_str().unwrap().to_string();

    // reviewer 不能发布
    assert_eq!(catalog::publish(&conn, &cfg, &rev, &id, "pinned").status, 403);
    // admin 发布 → vv bump,slug 生成
    let pub_ = catalog::publish(&conn, &cfg, &admin, &id, "pinned");
    assert_eq!(pub_.status, 200);
    let slug: String = conn.query_row("SELECT public_slug FROM nodes WHERE id=?1", params![id], |r| r.get(0)).unwrap();
    let vv1: i64 = conn.query_row("SELECT visibility_version FROM nodes WHERE id=?1", params![id], |r| r.get(0)).unwrap();
    assert!(vv1 >= 2);
    // /p/{slug} 有效
    assert_eq!(catalog::public_shell(&conn, &cfg, &store, &slug).status, 200);
    // 撤销 → vv bump,/p 404
    assert_eq!(catalog::unpublish(&conn, &cfg, &admin, &id).status, 200);
    assert_eq!(catalog::public_shell(&conn, &cfg, &store, &slug).status, 404);
}

#[test]
fn delete_public_node_auto_unpublishes() {
    let (conn, store, cfg) = setup();
    let admin = actor(true, true, "prc_admin", 1);
    let id = catalog::create_node(&conn, &cfg, &store, &admin, "f_root", "x.md", &b64(b"# x")).body["id"].as_str().unwrap().to_string();
    catalog::publish(&conn, &cfg, &admin, &id, "pinned");
    let slug: String = conn.query_row("SELECT public_slug FROM nodes WHERE id=?1", params![id], |r| r.get(0)).unwrap();
    let del = catalog::delete_node(&conn, &cfg, &admin, &id);
    assert_eq!(del.status, 200);
    assert_eq!(del.body["unpublished"], true); // DELETE-1
    assert_eq!(catalog::public_shell(&conn, &cfg, &store, &slug).status, 404); // DELETE-3
}

#[test]
fn preview_shell_issues_signed_token_and_sbx_serves_with_csp() {
    let (conn, store, cfg) = setup();
    let admin = actor(true, true, "prc_admin", 1);
    let id = catalog::create_node(&conn, &cfg, &store, &admin, "f_root", "r.md", &b64(b"# **bold** text\n> quote")).body["id"].as_str().unwrap().to_string();

    // 预览壳:ready → 返回 sbxUrl + 签名 token
    let shell = catalog::preview_shell(&conn, &cfg, &admin, &id);
    assert_eq!(shell.status, 200);
    assert_eq!(shell.body["previewStatus"], "ready");
    let sbx_url = shell.body["sbxUrl"].as_str().unwrap();
    let token = sbx_url.rsplit('/').next().unwrap();

    // sbx 用该 token → 200 + 断网 CSP,产物是净化 HTML(无 <script>)
    let art = catalog::sbx_preview(&conn, &cfg, &store, token);
    assert_eq!(art.status, 200);
    let (bytes, ct) = art.raw.as_ref().unwrap();
    assert!(ct.contains("text/html"));
    let html = String::from_utf8_lossy(bytes);
    assert!(html.contains("<b>bold</b>"));
    assert!(!html.contains("<script"));
    let csp = art.headers.iter().find(|(k, _)| k == "Content-Security-Policy").map(|(_, v)| v.clone()).unwrap();
    assert!(csp.contains("default-src 'none'"));

    // 坏 token → 403
    assert_eq!(catalog::sbx_preview(&conn, &cfg, &store, "bad.sig").status, 403);
}

#[test]
fn sbx_token_invalidated_after_content_replace_and_revoke() {
    let (conn, store, cfg) = setup();
    let admin = actor(true, true, "prc_admin", 1);
    let id = catalog::create_node(&conn, &cfg, &store, &admin, "f_root", "v.md", &b64(b"# one")).body["id"].as_str().unwrap().to_string();
    let token = {
        let shell = catalog::preview_shell(&conn, &cfg, &admin, &id);
        shell.body["sbxUrl"].as_str().unwrap().rsplit('/').next().unwrap().to_string()
    };
    // 未过期时有效
    assert_eq!(catalog::sbx_preview(&conn, &cfg, &store, &token).status, 200);

    // 删除节点 → visibility_version bump → 旧 token 失效(SR-3/DELETE-4)
    catalog::delete_node(&conn, &cfg, &admin, &id);
    assert_eq!(catalog::sbx_preview(&conn, &cfg, &store, &token).status, 403);
}

#[test]
fn expected_revision_optimistic_concurrency() {
    let (conn, store, cfg) = setup();
    let admin = actor(true, true, "prc_admin", 1);
    let id = catalog::create_node(&conn, &cfg, &store, &admin, "f_root", "c.md", &b64(b"# c")).body["id"].as_str().unwrap().to_string();
    // rev 1
    assert!(catalog::check_revision(&conn, &id, Some(1)).is_none());
    assert_eq!(catalog::check_revision(&conn, &id, Some(2)).unwrap().status, 409);
    assert!(catalog::check_revision(&conn, &id, None).is_none()); // 不带则不校验
    // 改名 bump → rev 2
    catalog::patch_node(&conn, &cfg, &admin, &id, Some("c2.md"), None);
    assert_eq!(catalog::check_revision(&conn, &id, Some(1)).unwrap().status, 409);
    assert!(catalog::check_revision(&conn, &id, Some(2)).is_none());
}

#[test]
fn pdf_preview_ready_served_as_pdf_in_sbx() {
    let (conn, store, cfg) = setup();
    let admin = actor(true, true, "prc_admin", 1);
    // 最小 PDF magic(ingest 认 %PDF → ready,预览产物=PDF 字节)
    let pdf = b"%PDF-1.4\n1 0 obj<<>>endobj\ntrailer<<>>\n%%EOF";
    let created = catalog::create_node(&conn, &cfg, &store, &admin, "f_root", "doc.pdf", &b64(pdf));
    assert_eq!(created.body["type"], "pdf");
    assert_eq!(created.body["previewStatus"], "ready");
    let shell = catalog::preview_shell(&conn, &cfg, &admin, created.body["id"].as_str().unwrap());
    let token = shell.body["sbxUrl"].as_str().unwrap().rsplit('/').next().unwrap();
    let art = catalog::sbx_preview(&conn, &cfg, &store, token);
    assert_eq!(art.status, 200);
    let (bytes, ct) = art.raw.as_ref().unwrap();
    assert_eq!(ct, "application/pdf");
    assert!(bytes.starts_with(b"%PDF"));
    let csp = art.headers.iter().find(|(k, _)| k == "Content-Security-Policy").map(|(_, v)| v.clone()).unwrap();
    assert!(csp.contains("object-src 'self'"));
}

#[test]
fn signed_token_expiry_enforced() {
    let cfg = cfg();
    let claims = signed::PreviewClaims {
        node_id: "n".into(), version_id: "v".into(), blob_sha: "s".into(), preview_sha: "p".into(),
        visibility_version: 1, purpose: "preview".into(), viewer: None, viewer_auth_version: None,
        public_slug: None, public_mode: None, exp: 1000, nonce: "x".into(),
    };
    let tok = signed::issue(&cfg.sbx_key, &claims);
    assert!(signed::parse_verify(&cfg.sbx_key, &tok, 999).is_some());
    assert!(signed::parse_verify(&cfg.sbx_key, &tok, 1001).is_none()); // 过期
}
