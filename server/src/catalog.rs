//! 目录/文件/版本/发布/下载/预览/public 端点(SDD §9 授权 · §10 边界 · §11 public · §14 signed)。
//! 处理函数按 Actor(会话解析结果)判权;CSRF/Origin 在 HTTP 层(main.rs §15)。

use crate::api::Resp;
use crate::audit::{self, Event};
use crate::auth;
use crate::config::Config;
use crate::content_store::ContentStore;
use crate::ingest;
use crate::signed::{self, PreviewClaims};
use base64::Engine;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};

pub struct Actor {
    pub principal_id: Option<String>,
    pub authed: bool,
    pub admin: bool,
    pub auth_version: i64,
    pub open: bool,
    pub email: Option<String>,
}
impl Actor {
    pub fn can_read(&self) -> bool {
        self.authed || self.open
    }
}

pub fn resolve_actor(conn: &Connection, cfg: &Config, cookie: Option<&str>) -> Actor {
    if let Some(tok) = cookie {
        if let Some((pid, av)) = auth::verify_session(tok, &cfg.signing_key) {
            let row: Option<(String, i64, String)> = conn
                .query_row(
                    "SELECT role, auth_version, email FROM principals WHERE id=?1 AND status='active'",
                    params![pid],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()
                .unwrap_or(None);
            if let Some((role, cur_av, email)) = row {
                if cur_av == av {
                    return Actor { principal_id: Some(pid), authed: true, admin: role == "admin", auth_version: av, open: cfg.open, email: Some(email) };
                }
            }
        }
    }
    Actor { principal_id: None, authed: false, admin: false, auth_version: 0, open: cfg.open, email: None }
}

fn now() -> i64 {
    auth::now_secs()
}

pub fn node_revision(conn: &Connection, id: &str) -> Option<i64> {
    conn.query_row("SELECT revision FROM nodes WHERE id=?1 AND status='active'", params![id], |r| r.get(0)).optional().unwrap_or(None)
}
/// CONC-2:带 expected_revision 的 mutation,不匹配 → 409。
pub fn check_revision(conn: &Connection, id: &str, expected: Option<i64>) -> Option<Resp> {
    if let Some(e) = expected {
        if node_revision(conn, id) != Some(e) {
            return Some(Resp::err(409, "版本冲突(expected_revision 不匹配),请刷新后重试"));
        }
    }
    None
}
fn require_read(a: &Actor) -> Option<Resp> {
    if a.can_read() { None } else { Some(Resp::err(401, "未认证")) }
}
fn require_admin(a: &Actor) -> Option<Resp> {
    if !a.authed && !a.open {
        return Some(Resp::err(401, "未认证"));
    }
    if !a.admin {
        return Some(Resp::err(403, "需要管理员权限"));
    }
    None
}

// ---- 版本/节点读取 ----
struct Ver {
    id: String,
    blob_sha: String,
    preview_sha: Option<String>,
    preview_mime: Option<String>,
    normalized_type: String,
    size: i64,
    preview_status: String,
}
fn current_version(conn: &Connection, node_id: &str) -> Option<Ver> {
    conn.query_row(
        "SELECT v.id, v.blob_sha, v.preview_sha, v.preview_mime, v.normalized_type, v.size_bytes, v.preview_status
         FROM versions v JOIN nodes n ON n.current_version_id=v.id WHERE n.id=?1",
        params![node_id],
        |r| Ok(Ver { id: r.get(0)?, blob_sha: r.get(1)?, preview_sha: r.get(2)?, preview_mime: r.get(3)?, normalized_type: r.get(4)?, size: r.get(5)?, preview_status: r.get(6)? }),
    )
    .optional()
    .unwrap_or(None)
}

struct NodeRow {
    id: String,
    folder_id: String,
    name: String,
    visibility_version: i64,
    public_mode: String,
    public_slug: Option<String>,
    allow_download: Option<i64>,
    #[allow(dead_code)]
    pub_version_id: Option<String>,
    pub_by: Option<String>,
    pub_at: Option<String>,
    updated_at: String,
}
fn get_node(conn: &Connection, id: &str) -> Option<NodeRow> {
    conn.query_row(
        "SELECT id, folder_id, name, visibility_version, public_mode, public_slug, allow_download, pub_version_id, pub_by, pub_at, updated_at
         FROM nodes WHERE id=?1 AND status='active'",
        params![id],
        |r| Ok(NodeRow {
            id: r.get(0)?, folder_id: r.get(1)?, name: r.get(2)?, visibility_version: r.get(3)?,
            public_mode: r.get(4)?, public_slug: r.get(5)?, allow_download: r.get(6)?,
            pub_version_id: r.get(7)?, pub_by: r.get(8)?, pub_at: r.get(9)?, updated_at: r.get(10)?,
        }),
    )
    .optional()
    .unwrap_or(None)
}

fn effective_allow_download(cfg: &Config, a: &Actor, n: &NodeRow, v: &Ver) -> bool {
    if v.preview_status == "unsafe" {
        return a.admin; // 仅 admin 隔离下载
    }
    if let Some(flag) = n.allow_download {
        return flag != 0; // DOWNLOAD-4 per-node 覆盖
    }
    if a.admin { cfg.download_admin } else if a.authed { cfg.download_reviewer } else { cfg.download_public }
}

fn node_json(conn: &Connection, cfg: &Config, a: &Actor, n: &NodeRow) -> Value {
    let v = current_version(conn, &n.id);
    let (vtype, vstatus, vid, sha, size, can_dl) = match &v {
        Some(v) => (v.normalized_type.clone(), v.preview_status.clone(), v.id.clone(), v.blob_sha.clone(), v.size, effective_allow_download(cfg, a, n, v)),
        None => ("txt".into(), "pending".into(), String::new(), String::new(), 0, false),
    };
    json!({
        "id": n.id,
        "name": n.name,
        "folderId": n.folder_id,
        "type": vtype,
        "previewStatus": vstatus,
        "versionId": vid,
        "blobSha": sha,
        "sizeBytes": size,
        "updated": n.updated_at,
        "publicMode": n.public_mode,
        "publicSlug": n.public_slug,
        "canDownload": can_dl,
        "publishedBy": n.pub_by,
        "publishedAt": n.pub_at,
    })
}

// ---- GET /api/tree ----
pub fn tree(conn: &Connection, _cfg: &Config, a: &Actor) -> Resp {
    if let Some(r) = require_read(a) {
        return r; // TREE-1:匿名 401
    }
    let mut stmt = conn.prepare("SELECT id, parent_id, name FROM folders WHERE status='active' ORDER BY sort_order, name").unwrap();
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?, r.get::<_, String>(2)?)))
        .unwrap();
    let mut arr = vec![];
    for row in rows.flatten() {
        let cnt: i64 = conn.query_row("SELECT COUNT(*) FROM nodes WHERE folder_id=?1 AND status='active'", params![row.0], |r| r.get(0)).unwrap_or(0);
        arr.push(json!({ "id": row.0, "parentId": row.1, "name": row.2, "fileCount": cnt }));
    }
    Resp::ok(json!({ "folders": arr }))
}

// ---- GET /api/folders/{id}/nodes(列表)----
pub fn list_nodes(conn: &Connection, cfg: &Config, a: &Actor, folder_id: &str) -> Resp {
    if let Some(r) = require_read(a) {
        return r;
    }
    let mut stmt = conn.prepare("SELECT id FROM nodes WHERE folder_id=?1 AND status='active' ORDER BY name").unwrap();
    let ids: Vec<String> = stmt.query_map(params![folder_id], |r| r.get(0)).unwrap().flatten().collect();
    let arr: Vec<Value> = ids.iter().filter_map(|id| get_node(conn, id)).map(|n| node_json(conn, cfg, a, &n)).collect();
    Resp::ok(json!({ "nodes": arr }))
}

// ---- GET /api/nodes/{id} ----
pub fn get_node_api(conn: &Connection, cfg: &Config, a: &Actor, id: &str) -> Resp {
    if let Some(r) = require_read(a) {
        return r;
    }
    match get_node(conn, id) {
        Some(n) => Resp::ok(node_json(conn, cfg, a, &n)),
        None => Resp::err(404, "不存在"),
    }
}

// ---- POST /api/nodes(上传:JSON base64)----
pub fn create_node(conn: &Connection, cfg: &Config, store: &ContentStore, a: &Actor, folder_id: &str, name: &str, content_b64: &str) -> Resp {
    if let Some(r) = require_admin(a) {
        return r;
    }
    if name.trim().is_empty() {
        return Resp::err(400, "文件名不能为空");
    }
    let bytes = match base64::engine::general_purpose::STANDARD.decode(content_b64) {
        Ok(b) => b,
        Err(_) => return Resp::err(400, "content 需 base64"),
    };
    if bytes.len() > ingest::MAX_BLOB_BYTES {
        return Resp::err(413, "文件超过大小上限");
    }
    let node_id = auth::new_id("n");
    match store_version(conn, store, &node_id, name, &bytes, a) {
        Ok(vid) => {
            let t = now().to_string();
            if let Err(e) = conn.execute(
                "INSERT INTO nodes(id, folder_id, name, current_version_id, created_at, updated_at) VALUES(?1,?2,?3,?4,?5,?5)",
                params![node_id, folder_id, name, vid, t],
            ) {
                return Resp::err(500, &format!("写入节点失败: {e}"));
            }
            match get_node(conn, &node_id) {
                Some(n) => Resp::ok(node_json(conn, cfg, a, &n)),
                None => Resp::err(500, "创建后读取失败"),
            }
        }
        Err(e) => Resp::err(500, &e),
    }
}

fn store_version(conn: &Connection, store: &ContentStore, node_id: &str, name: &str, bytes: &[u8], a: &Actor) -> Result<String, String> {
    let blob_sha = store.put_blob(bytes)?;
    let ing = ingest::ingest(name, bytes);
    let preview_sha = match &ing.preview {
        Some(p) => Some(store.put_preview(p)?),
        None => None,
    };
    let preview_mime = if ing.preview.is_some() { Some(ing.preview_content_type.clone()) } else { None };
    let vid = auth::new_id("v");
    conn.execute(
        "INSERT INTO versions(id, node_id, blob_sha, preview_sha, preview_mime, mime, normalized_type, size_bytes, preview_status, created_by, created_at)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
        params![vid, node_id, blob_sha, preview_sha, preview_mime, ing.mime, ing.normalized_type, bytes.len() as i64, ing.preview_status, a.email, now().to_string()],
    )
    .map_err(|e| e.to_string())?;
    Ok(vid)
}

// ---- POST /api/nodes/{id}/versions(替换内容)----
pub fn replace_version(conn: &Connection, cfg: &Config, store: &ContentStore, a: &Actor, id: &str, name: &str, content_b64: &str) -> Resp {
    if let Some(r) = require_admin(a) {
        return r;
    }
    let node = match get_node(conn, id) {
        Some(n) => n,
        None => return Resp::err(404, "不存在"),
    };
    let bytes = match base64::engine::general_purpose::STANDARD.decode(content_b64) {
        Ok(b) => b,
        Err(_) => return Resp::err(400, "content 需 base64"),
    };
    if bytes.len() > ingest::MAX_BLOB_BYTES {
        return Resp::err(413, "文件超过大小上限");
    }
    let fname = if name.is_empty() { node.name.clone() } else { name.to_string() };
    match store_version(conn, store, id, &fname, &bytes, a) {
        Ok(vid) => {
            let _ = conn.execute("UPDATE nodes SET current_version_id=?1, updated_at=?2, revision=revision+1 WHERE id=?3", params![vid, now().to_string(), id]);
            Resp::ok(node_json(conn, cfg, a, &get_node(conn, id).unwrap()))
        }
        Err(e) => Resp::err(500, &e),
    }
}

// ---- PATCH /api/nodes/{id}(改名/移动)----
pub fn patch_node(conn: &Connection, cfg: &Config, a: &Actor, id: &str, name: Option<&str>, folder_id: Option<&str>) -> Resp {
    if let Some(r) = require_admin(a) {
        return r;
    }
    if get_node(conn, id).is_none() {
        return Resp::err(404, "不存在");
    }
    if let Some(nm) = name {
        if !nm.trim().is_empty() {
            let _ = conn.execute("UPDATE nodes SET name=?1, updated_at=?2, revision=revision+1 WHERE id=?3", params![nm, now().to_string(), id]);
        }
    }
    if let Some(fid) = folder_id {
        let _ = conn.execute("UPDATE nodes SET folder_id=?1, updated_at=?2 WHERE id=?3", params![fid, now().to_string(), id]); // FS-1:id 不变
    }
    Resp::ok(node_json(conn, cfg, a, &get_node(conn, id).unwrap()))
}

// ---- DELETE /api/nodes/{id}(软删 + 删除联动 DELETE-1..5)----
pub fn delete_node(conn: &Connection, cfg: &Config, a: &Actor, id: &str) -> Resp {
    if let Some(r) = require_admin(a) {
        return r;
    }
    let node = match get_node(conn, id) {
        Some(n) => n,
        None => return Resp::err(404, "不存在"),
    };
    let was_public = node.public_mode != "none";
    let t = now().to_string();
    // 软删 + bump visibility_version(DELETE-2)+ 失效 slug(DELETE-3)
    let _ = conn.execute(
        "UPDATE nodes SET status='deleted', deleted_at=?1, updated_at=?1, visibility='private', public_mode='none', public_slug=NULL, visibility_version=visibility_version+1, revision=revision+1 WHERE id=?2",
        params![t, id],
    );
    audit::record(conn, audit::dir_for(&cfg.db_path).as_deref(), &Event { event_type: "node.delete", actor_id: a.principal_id.as_deref(), target_type: Some("node"), target_id: Some(id), result: "ok", metadata: json!({ "unpublished": was_public }) });
    Resp::ok(json!({ "ok": true, "unpublished": was_public }))
}

// ---- POST /api/nodes/{id}/publish ----
pub fn publish(conn: &Connection, cfg: &Config, a: &Actor, id: &str, mode: &str) -> Resp {
    if let Some(r) = require_admin(a) {
        return r;
    }
    if mode != "pinned" && mode != "latest" {
        return Resp::err(400, "mode 需 pinned|latest");
    }
    let node = match get_node(conn, id) {
        Some(n) => n,
        None => return Resp::err(404, "不存在"),
    };
    let v = match current_version(conn, id) {
        Some(v) => v,
        None => return Resp::err(409, "节点尚无版本"),
    };
    let slug = node.public_slug.clone().unwrap_or_else(|| format!("sh-{}", &auth::new_id("")[1..9]));
    let t = now().to_string();
    let _ = conn.execute(
        "UPDATE nodes SET visibility='public', public_mode=?1, public_slug=?2, visibility_version=visibility_version+1, revision=revision+1,
         pub_version_id=?3, pub_blob_sha=?4, pub_by=?5, pub_at=?6, updated_at=?6 WHERE id=?7",
        params![mode, slug, v.id, v.blob_sha, a.email, t, id],
    );
    audit::record(conn, audit::dir_for(&cfg.db_path).as_deref(), &Event { event_type: "node.publish", actor_id: a.principal_id.as_deref(), target_type: Some("node"), target_id: Some(id), result: "ok", metadata: json!({ "mode": mode, "slug": slug }) });
    let mut body = node_json(conn, cfg, a, &get_node(conn, id).unwrap());
    body["publicUrl"] = json!(format!("{}/p/{}", cfg.app_origin, slug));
    Resp::ok(body)
}

// ---- POST /api/nodes/{id}/unpublish ----
pub fn unpublish(conn: &Connection, cfg: &Config, a: &Actor, id: &str) -> Resp {
    if let Some(r) = require_admin(a) {
        return r;
    }
    if get_node(conn, id).is_none() {
        return Resp::err(404, "不存在");
    }
    let _ = conn.execute(
        "UPDATE nodes SET visibility='private', public_mode='none', public_slug=NULL, visibility_version=visibility_version+1, revision=revision+1,
         pub_version_id=NULL, pub_blob_sha=NULL, pub_by=NULL, pub_at=NULL, updated_at=?1 WHERE id=?2",
        params![now().to_string(), id],
    );
    audit::record(conn, audit::dir_for(&cfg.db_path).as_deref(), &Event { event_type: "node.unpublish", actor_id: a.principal_id.as_deref(), target_type: Some("node"), target_id: Some(id), result: "ok", metadata: Value::Null });
    Resp::ok(json!({ "ok": true }))
}

// ---- GET /api/nodes/{id}/download(attachment)----
pub fn download(conn: &Connection, cfg: &Config, store: &ContentStore, a: &Actor, id: &str) -> Resp {
    if let Some(r) = require_read(a) {
        return r;
    }
    let node = match get_node(conn, id) {
        Some(n) => n,
        None => return Resp::err(404, "不存在"),
    };
    let v = match current_version(conn, id) {
        Some(v) => v,
        None => return Resp::err(404, "无版本"),
    };
    if !effective_allow_download(cfg, a, &node, &v) {
        return Resp::err(403, "下载未开启");
    }
    let bytes = match store.read_blob(&v.blob_sha) {
        Some(b) => b,
        None => return Resp::err(404, "内容缺失"),
    };
    audit::record(conn, audit::dir_for(&cfg.db_path).as_deref(), &Event { event_type: "node.download", actor_id: a.principal_id.as_deref(), target_type: Some("node"), target_id: Some(id), result: "ok", metadata: json!({ "blob_sha": v.blob_sha }) });
    // 原件永远 attachment + nosniff(§10)。文件名 ASCII 化 + RFC5987 filename* 保留原名(header 只能 ASCII)。
    let ascii = ascii_fallback(&node.name);
    let enc = rfc5987(&node.name);
    Resp::bytes(200, bytes, "application/octet-stream", vec![
        ("Content-Disposition".into(), format!("attachment; filename=\"{ascii}\"; filename*=UTF-8''{enc}")),
        ("X-Content-Type-Options".into(), "nosniff".into()),
        ("Cache-Control".into(), "no-store".into()),
    ])
}

// ---- GET /api/nodes/{id}/preview(预览壳)----
pub fn preview_shell(conn: &Connection, cfg: &Config, a: &Actor, id: &str) -> Resp {
    if let Some(r) = require_read(a) {
        return r;
    }
    let node = match get_node(conn, id) {
        Some(n) => n,
        None => return Resp::err(404, "不存在"),
    };
    let v = match current_version(conn, id) {
        Some(v) => v,
        None => return Resp::err(404, "无版本"),
    };
    if v.preview_status != "ready" || v.preview_sha.is_none() {
        // 铁律:未就绪不 inline,只回状态(前端渲染 §7 六态)
        return Resp::ok(json!({ "previewStatus": v.preview_status, "name": node.name, "type": v.normalized_type }));
    }
    let claims = PreviewClaims {
        node_id: node.id.clone(),
        version_id: v.id.clone(),
        blob_sha: v.blob_sha.clone(),
        preview_sha: v.preview_sha.clone().unwrap(),
        visibility_version: node.visibility_version,
        purpose: "preview".into(),
        viewer: a.principal_id.clone(),
        viewer_auth_version: Some(a.auth_version),
        public_slug: None,
        public_mode: None,
        exp: now() + signed::TTL_SECS,
        nonce: signed::nonce(),
    };
    let token = signed::issue(&cfg.sbx_key, &claims);
    Resp::ok(json!({
        "previewStatus": "ready",
        "name": node.name,
        "type": v.normalized_type,
        "sbxUrl": format!("{}/sbx/preview/{}", cfg.sbx_origin(), token),
    }))
}

// ---- GET /sbx/preview/{token}(sandbox origin:预览产物 + 断网 CSP)----
pub fn sbx_preview(conn: &Connection, cfg: &Config, store: &ContentStore, token: &str) -> Resp {
    let claims = match signed::parse_verify(&cfg.sbx_key, token, now()) {
        Some(c) => c,
        None => return Resp::err(403, "token 无效或已过期"),
    };
    // 节点当前状态
    let node = match get_node(conn, &claims.node_id) {
        Some(n) => n,
        None => return Resp::err(403, "节点不存在"),
    };
    if node.visibility_version != claims.visibility_version {
        return Resp::err(403, "版本已变化(visibility_version 不匹配)"); // SR-3 / DELETE-4
    }
    let v = match current_version(conn, &claims.node_id) {
        Some(v) => v,
        None => return Resp::err(403, "无版本"),
    };
    if v.id != claims.version_id {
        return Resp::err(403, "version 不属于该节点"); // SR-4
    }
    if v.preview_sha.as_deref() != Some(claims.preview_sha.as_str()) {
        return Resp::err(403, "preview_sha 不匹配"); // SR-5
    }
    // SR-6 private token:即时撤权(REVOKE-2)
    if let (Some(viewer), Some(vav)) = (&claims.viewer, claims.viewer_auth_version) {
        let ok: Option<i64> = conn
            .query_row("SELECT auth_version FROM principals WHERE id=?1 AND status='active'", params![viewer], |r| r.get(0))
            .optional()
            .unwrap_or(None);
        if ok != Some(vav) {
            return Resp::err(403, "查看者已撤权");
        }
    }
    // SR-7 public token:slug 仍指向该 node
    if let Some(slug) = &claims.public_slug {
        if node.public_slug.as_deref() != Some(slug.as_str()) || node.public_mode == "none" {
            return Resp::err(403, "公开链接已撤销");
        }
    }

    let bytes = match store.read_preview(&claims.preview_sha) {
        Some(b) => b,
        None => return Resp::err(404, "预览产物缺失"),
    };
    let fa = format!("frame-ancestors {} {}", cfg.app_origin, cfg.api_origin());
    let ct = v.preview_mime.clone().unwrap_or_else(|| "text/html; charset=utf-8".to_string());
    // 按预览产物类型选断网 CSP:pdf 走浏览器内置渲染,image 直出,其余为净化 HTML
    let csp = if ct.starts_with("application/pdf") {
        format!("default-src 'none'; object-src 'self'; plugin-types application/pdf; img-src 'self'; {fa}")
    } else if ct.starts_with("image/") {
        format!("default-src 'none'; img-src 'self' data:; style-src 'unsafe-inline'; {fa}")
    } else {
        format!("default-src 'none'; style-src 'unsafe-inline'; img-src 'self' data:; font-src 'self' data:; {fa}")
    };
    Resp::bytes(200, bytes, &ct, vec![
        ("Content-Security-Policy".into(), csp),
        ("X-Content-Type-Options".into(), "nosniff".into()),
        ("Cache-Control".into(), "no-store".into()),
    ])
}

// ---- GET /p/{slug}(公开预览壳)----
pub fn public_shell(conn: &Connection, cfg: &Config, store: &ContentStore, slug: &str) -> Resp {
    let _ = store;
    let id: Option<String> = conn
        .query_row("SELECT id FROM nodes WHERE public_slug=?1 AND public_mode!='none' AND status='active'", params![slug], |r| r.get(0))
        .optional()
        .unwrap_or(None);
    let node = match id.and_then(|id| get_node(conn, &id)) {
        Some(n) => n,
        None => return Resp::err(404, "链接不存在或已撤销"), // DELETE-3
    };
    let v = match current_version(conn, &node.id) {
        Some(v) => v,
        None => return Resp::err(404, "无版本"),
    };
    if v.preview_status != "ready" || v.preview_sha.is_none() {
        return Resp::ok(json!({ "previewStatus": v.preview_status, "name": node.name, "type": v.normalized_type, "public": true }));
    }
    let claims = PreviewClaims {
        node_id: node.id.clone(),
        version_id: v.id.clone(),
        blob_sha: v.blob_sha.clone(),
        preview_sha: v.preview_sha.clone().unwrap(),
        visibility_version: node.visibility_version,
        purpose: "preview".into(),
        viewer: None,
        viewer_auth_version: None,
        public_slug: Some(slug.to_string()),
        public_mode: Some(node.public_mode.clone()),
        exp: now() + signed::TTL_SECS,
        nonce: signed::nonce(),
    };
    let token = signed::issue(&cfg.sbx_key, &claims);
    Resp::ok(json!({
        "previewStatus": "ready",
        "name": node.name,
        "type": v.normalized_type,
        "public": true,
        "mode": node.public_mode,
        "sbxUrl": format!("{}/sbx/preview/{}", cfg.sbx_origin(), token),
    }))
}

// ---- 文件夹 ----
pub fn create_folder(conn: &Connection, a: &Actor, parent_id: Option<&str>, name: &str) -> Resp {
    if let Some(r) = require_admin(a) {
        return r;
    }
    if name.trim().is_empty() {
        return Resp::err(400, "名称不能为空");
    }
    let id = auth::new_id("f");
    let t = now().to_string();
    let _ = conn.execute("INSERT INTO folders(id, parent_id, name, created_at, updated_at) VALUES(?1,?2,?3,?4,?4)", params![id, parent_id, name, t]);
    Resp::ok(json!({ "id": id, "parentId": parent_id, "name": name }))
}
pub fn delete_folder(conn: &Connection, a: &Actor, id: &str, cascade: bool) -> Resp {
    if let Some(r) = require_admin(a) {
        return r;
    }
    let parent: Option<Option<String>> = conn
        .query_row("SELECT parent_id FROM folders WHERE id=?1 AND status='active'", params![id], |r| r.get(0))
        .optional()
        .unwrap_or(None);
    let Some(parent_id) = parent else {
        return Resp::err(404, "文件夹不存在");
    };
    if parent_id.is_none() {
        return Resp::err(400, "不能删除根文件夹");
    }
    let n: i64 = conn
        .query_row(
            "WITH RECURSIVE subtree(id) AS (
                SELECT id FROM folders WHERE id=?1 AND status='active'
                UNION ALL
                SELECT f.id FROM folders f JOIN subtree s ON f.parent_id=s.id WHERE f.status='active'
             )
             SELECT COUNT(*) FROM nodes WHERE status='active' AND folder_id IN (SELECT id FROM subtree)",
            params![id],
            |r| r.get(0),
        )
        .unwrap_or(0);
    let child_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM folders WHERE parent_id=?1 AND status='active'", params![id], |r| r.get(0))
        .unwrap_or(0);
    if (n > 0 || child_count > 0) && !cascade {
        return Resp::err(409, "文件夹非空,需 cascade");
    }
    let t = now().to_string();
    if cascade {
        let _ = conn.execute(
            "WITH RECURSIVE subtree(id) AS (
                SELECT id FROM folders WHERE id=?2 AND status='active'
                UNION ALL
                SELECT f.id FROM folders f JOIN subtree s ON f.parent_id=s.id WHERE f.status='active'
             )
             UPDATE nodes SET status='deleted', deleted_at=?1, updated_at=?1, public_mode='none', public_slug=NULL, visibility_version=visibility_version+1, revision=revision+1
             WHERE status='active' AND folder_id IN (SELECT id FROM subtree)",
            params![t, id],
        );
    }
    let _ = conn.execute(
        "WITH RECURSIVE subtree(id) AS (
            SELECT id FROM folders WHERE id=?2 AND status='active'
            UNION ALL
            SELECT f.id FROM folders f JOIN subtree s ON f.parent_id=s.id WHERE f.status='active'
         )
         UPDATE folders SET status='deleted', deleted_at=?1, updated_at=?1 WHERE id IN (SELECT id FROM subtree)",
        params![t, id],
    );
    Resp::ok(json!({ "ok": true }))
}

/// ASCII 回退文件名(非 ASCII / 引号 / 控制字符 → '_'),用于旧客户端。
fn ascii_fallback(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_ascii() && c != '"' && c != '\\' && !c.is_ascii_control() { c } else { '_' })
        .collect()
}

/// RFC5987 百分号编码(UTF-8),用于 filename*,保留原始中文名。
fn rfc5987(name: &str) -> String {
    let mut out = String::new();
    for b in name.as_bytes() {
        let c = *b;
        // unreserved: ALPHA / DIGIT / -._~
        if c.is_ascii_alphanumeric() || matches!(c, b'-' | b'.' | b'_' | b'~') {
            out.push(c as char);
        } else {
            out.push_str(&format!("%{c:02X}"));
        }
    }
    out
}
