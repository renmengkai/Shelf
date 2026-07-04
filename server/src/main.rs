//! CLI + HTTP 服务(app origin :PORT + sandbox origin :PORT+1)。
//! 命令:init | invite | bootstrap-admin | mail-test | seed | doctor <config|routes|storage> | serve

use shelf_server::catalog::{self, Actor};
use shelf_server::{api, auth, config::Config, content_store::ContentStore, db, doctor, mail};
use rusqlite::params;
use std::path::Path;

fn load_config() -> Result<Config, String> {
    let _ = dotenvy::dotenv();
    let toml_path = std::env::var("SHELF_CONFIG").unwrap_or_else(|_| "shelf.toml".into());
    let toml_text = std::fs::read_to_string(&toml_path).unwrap_or_default();
    Config::from_parts(&toml_text, |k| std::env::var(k).ok())
}

fn content_root(cfg: &Config) -> std::path::PathBuf {
    Path::new(&cfg.db_path).parent().unwrap_or(Path::new(".shelf")).to_path_buf()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("help");
    let cfg = match load_config() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("配置错误: {e}");
            std::process::exit(1);
        }
    };

    match cmd {
        "init" => match db::open(&cfg.db_path) {
            Ok(_) => {
                let _ = ContentStore::new(&content_root(&cfg));
                println!("已初始化 {} 与内容库", cfg.db_path);
            }
            Err(e) => die::<()>(e),
        },
        "invite" | "bootstrap-admin" => {
            let is_admin = cmd == "bootstrap-admin" || args.iter().any(|a| a == "--admin");
            let email = arg_value(&args, "--email");
            let conn = db::open(&cfg.db_path).unwrap_or_else(die);
            if cmd == "bootstrap-admin" {
                let n: i64 = conn.query_row("SELECT COUNT(*) FROM principals", [], |r| r.get(0)).unwrap_or(0);
                if n > 0 {
                    eprintln!("BOOT-1:principals 非空,拒绝 bootstrap-admin");
                    std::process::exit(1);
                }
            }
            let role = if is_admin { "admin" } else { "reviewer" };
            match api::create_invite(&conn, &cfg, role, email.as_deref(), 7 * 24 * 3600) {
                Ok((link, _)) => {
                    println!("已创建 {role} 邀请(7 天有效):\n  {link}");
                }
                Err(e) => die(e),
            }
        }
        "seed" => seed(&cfg),
        "import" | "sync" => {
            let path = args.get(2).cloned().unwrap_or_else(|| {
                eprintln!("用法: shelf import <目录> [--folder <folder_id>]");
                std::process::exit(1);
            });
            let folder = arg_value(&args, "--folder").unwrap_or_else(|| "f_root".into());
            let conn = db::open(&cfg.db_path).unwrap_or_else(die);
            let store = ContentStore::new(&content_root(&cfg)).unwrap_or_else(die);
            // 确保目标文件夹存在
            let exists: i64 = conn.query_row("SELECT COUNT(*) FROM folders WHERE id=?1", params![folder], |r| r.get(0)).unwrap_or(0);
            if exists == 0 {
                let t = auth::now_secs().to_string();
                let _ = conn.execute("INSERT INTO folders(id,parent_id,name,created_at,updated_at) VALUES(?1,NULL,'导入',?2,?2)", params![folder, t]);
            }
            let admin = Actor { principal_id: Some("prc_cli".into()), authed: true, admin: true, auth_version: 1, open: false, email: Some("cli@x.com".into()) };
            match shelf_server::import::import_dir(&conn, &cfg, &store, &admin, std::path::Path::new(&path), &folder) {
                Ok(rep) => {
                    println!("导入完成:{} 文件 / {} 子文件夹;跳过 {} 项", rep.imported, rep.folders, rep.skipped.len());
                    for s in rep.skipped.iter().take(10) {
                        println!("  · 跳过 {s}");
                    }
                }
                Err(e) => die(e),
            }
        }
        "mail-test" => {
            let to = args.get(2).cloned().unwrap_or_else(|| {
                eprintln!("用法: shelf mail-test <收件邮箱>");
                std::process::exit(1);
            });
            if let Err(e) = cfg.validate() {
                eprintln!("配置校验失败: {e}");
                std::process::exit(1);
            }
            let mailer = mail::build(&cfg.mail).unwrap_or_else(die);
            let link = format!("{}/set-password?token=TEST", cfg.app_origin);
            let subject = format!("{} · 测试邮件", cfg.app_name);
            let email = mail::Email { to: &to, subject: &subject, magic_link: &link, expiry: &mail::humanize_ttl(cfg.magic_ttl_secs), product_name: &cfg.app_name };
            match mailer.send(&email) {
                Ok(_) => println!("已通过 transport={} 发送到 {to}", mailer.name()),
                Err(e) => die(e),
            }
        }
        "doctor" => {
            let which = args.get(2).map(|s| s.as_str()).unwrap_or("config");
            std::process::exit(doctor::run(&cfg, which));
        }
        "install-deps" => match shelf_server::tunnel::version() {
            Some(v) => println!("cloudflared 已就绪:{v}"),
            None => {
                eprintln!("未找到 cloudflared。请安装:https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/downloads/");
                std::process::exit(1);
            }
        },
        "down" => {
            let purge = args.iter().any(|a| a == "--purge");
            if purge && arg_value(&args, "--confirm").as_deref() != Some("PURGE") {
                eprintln!("--purge 会删除本地数据(高危),需附 --confirm PURGE");
                std::process::exit(1);
            }
            match shelf_server::tunnel::down(purge, &content_root(&cfg)) {
                Ok(_) => println!("已清理隧道{}", if purge { " + 数据(--purge)" } else { "(数据保留)" }),
                Err(e) => die(e),
            }
        }
        "serve" => {
            let tunnel = arg_value(&args, "--mode").as_deref() == Some("tunnel");
            serve(cfg, tunnel);
        }
        _ => {
            eprintln!("用法: shelf <init|invite|bootstrap-admin|seed|import|mail-test|doctor|install-deps|serve|down>  (见 README.md)");
        }
    }
}

/// 建演示数据:文件夹 + 若干文本/图片节点。
fn seed(cfg: &Config) {
    use base64::Engine;
    let conn = db::open(&cfg.db_path).unwrap_or_else(die);
    let store = ContentStore::new(&content_root(cfg)).unwrap_or_else(die);
    let admin = Actor { principal_id: Some("prc_seed".into()), authed: true, admin: true, auth_version: 1, open: false, email: Some("seed@x.com".into()) };
    let t = auth::now_secs().to_string();
    let mkf = |id: &str, parent: Option<&str>, name: &str| {
        let _ = conn.execute("INSERT OR IGNORE INTO folders(id,parent_id,name,created_at,updated_at) VALUES(?1,?2,?3,?4,?4)", params![id, parent, name, t]);
    };
    mkf("f_root", None, "全部文件");
    mkf("f_deliver", Some("f_root"), "交付文档");
    mkf("f_data", Some("f_root"), "数据与报表");
    let b64 = |s: &[u8]| base64::engine::general_purpose::STANDARD.encode(s);
    let md = "# AutoForge 交付说明\n\n> 机密 · 仅查阅人\n\n## 1. 范围\n本次交付 **本地内核** 与安全预览网关。";
    catalog::create_node(&conn, cfg, &store, &admin, "f_deliver", "交付说明.md", &b64(md.as_bytes()));
    catalog::create_node(&conn, cfg, &store, &admin, "f_data", "路由矩阵.csv", &b64(b"route,method,reviewer,admin\n/api/tree,GET,200,200\n/api/nodes,POST,403,200"));
    catalog::create_node(&conn, cfg, &store, &admin, "f_data", "config.json", &b64(b"{\n  \"mode\": \"tunnel\",\n  \"transport\": \"resend\"\n}"));
    println!("已写入演示数据(3 文件夹 / 3 文件)。启动后可用 reviewer/admin 会话浏览。");
}

fn serve(cfg: Config, tunnel: bool) {
    if let Err(e) = cfg.validate() {
        eprintln!("配置校验失败(§25 AUTH-2/EMAIL-4): {e}");
        std::process::exit(1);
    }
    let root = content_root(&cfg);
    let _ = ContentStore::new(&root);
    let _ = db::open(&cfg.db_path).unwrap_or_else(die); // 确保 schema 就位

    // tunnel 模式:起 cloudflared quick 隧道暴露 app origin(公开 URL 打印到日志)
    let mut _tunnel_child = None;
    if tunnel {
        match shelf_server::tunnel::spawn_quick(cfg.port) {
            Ok(child) => {
                println!("cloudflared quick 隧道启动中(公开 URL 见其输出)…");
                _tunnel_child = Some(child);
            }
            Err(e) => eprintln!("隧道启动失败(继续本地服务): {e}"),
        }
    }

    // ── sandbox origin(:PORT+1)独立线程,只服务 /sbx/preview/{token} ──
    {
        let cfg = cfg.clone();
        let root = root.clone();
        let addr = format!("{}:{}", cfg.bind, cfg.sbx_port());
        std::thread::spawn(move || {
            let conn = db::open(&cfg.db_path).expect("sbx db");
            let store = ContentStore::new(&root).expect("sbx store");
            let server = tiny_http::Server::http(&addr).expect("sbx listen");
            for request in server.incoming_requests() {
                let path = request.url().split('?').next().unwrap_or("").to_string();
                let seg: Vec<&str> = path.trim_matches('/').split('/').collect();
                let resp = if request.method().as_str() == "GET" && seg.len() == 3 && seg[0] == "sbx" && seg[1] == "preview" {
                    catalog::sbx_preview(&conn, &cfg, &store, seg[2])
                } else {
                    api::Resp::err(404, "not found")
                };
                respond(request, resp, &cfg);
            }
        });
    }

    // ── app origin(:PORT)──
    let conn = db::open(&cfg.db_path).unwrap_or_else(die);
    let store = ContentStore::new(&root).unwrap_or_else(die);
    let mailer = mail::build(&cfg.mail).unwrap_or_else(die);
    let addr = format!("{}:{}", cfg.bind, cfg.port);
    let server = tiny_http::Server::http(&addr).unwrap_or_else(|e| {
        eprintln!("无法监听 {addr}: {e}");
        std::process::exit(1);
    });
    println!("shelf-server 已启动:app http://{addr} · sbx http://{}:{}", cfg.bind, cfg.sbx_port());
    println!("  transport={} · app_origin={}", mailer.name(), cfg.app_origin);

    for mut request in server.incoming_requests() {
        let method = request.method().as_str().to_string();
        let raw = request.url().to_string();
        let path = raw.split('?').next().unwrap_or("").to_string();
        let query = raw.splitn(2, '?').nth(1).unwrap_or("").to_string();
        let cookie = header(&request, "Cookie").and_then(|c| cookie_val(&c, "shelf_session"));
        let origin = header(&request, "Origin");
        let csrf_hdr = header(&request, "X-CSRF");
        let content_type = header(&request, "Content-Type").unwrap_or_default();
        let is_multipart = content_type.starts_with("multipart/form-data");
        let mut body_bytes = Vec::new();
        let _ = request.as_reader().read_to_end(&mut body_bytes);
        let body = String::from_utf8_lossy(&body_bytes).to_string();
        let j: serde_json::Value = serde_json::from_str(&body).unwrap_or(serde_json::Value::Null);
        let s = |k: &str| j.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();

        let actor = catalog::resolve_actor(&conn, &cfg, cookie.as_deref());
        let seg: Vec<&str> = path.trim_matches('/').split('/').filter(|x| !x.is_empty()).collect();
        let m = method.as_str();

        // §15 CSRF/Origin:写路由需 Origin 匹配;非 multipart 再要 X-CSRF 双提交(M-4/M-5;/api/auth/* 豁免)
        let is_auth = seg.len() >= 2 && seg[0] == "api" && seg[1] == "auth";
        let is_mutation = matches!(m, "POST" | "PATCH" | "DELETE") && !is_auth && seg.first() == Some(&"api");
        if is_mutation {
            if !origin_allowed(&cfg, origin.as_deref()) {
                respond(request, api::Resp::err(403, "Origin 校验失败(CSRF 防护)"), &cfg);
                continue;
            }
            if !is_multipart {
                if let Some(pid) = &actor.principal_id {
                    if csrf_hdr.as_deref() != Some(auth::csrf_token(pid, &cfg.signing_key).as_str()) {
                        respond(request, api::Resp::err(403, "缺少或错误的 CSRF token"), &cfg);
                        continue;
                    }
                }
            }
            if let ["api", "nodes", id, ..] = seg.as_slice() {
                let expected = j.get("expectedRevision").and_then(|v| v.as_i64());
                if let Some(bad) = catalog::check_revision(&conn, id, expected) {
                    respond(request, bad, &cfg);
                    continue;
                }
            }
        }

        // multipart 上传:POST /api/nodes(file + folderId 字段)
        if m == "POST" && seg.as_slice() == ["api", "nodes"] && is_multipart {
            let resp = handle_multipart_upload(&conn, &cfg, &store, &actor, &content_type, &body_bytes);
            respond(request, resp, &cfg);
            continue;
        }

        // 单文件形态:app origin 上非 api/p/sbx 的 GET → 嵌入的前端 SPA(静态资源 + 客户端路由回退)。
        if m == "GET" && !matches!(seg.first(), Some(&"api") | Some(&"p") | Some(&"sbx")) {
            respond(request, shelf_server::assets::serve(&path), &cfg);
            continue;
        }

        let resp = route(&conn, &cfg, &store, &*mailer, &actor, m, &seg, &query, &s, cookie.as_deref());
        respond(request, resp, &cfg);
    }
}

#[allow(clippy::too_many_arguments)]
fn route(
    conn: &rusqlite::Connection,
    cfg: &Config,
    store: &ContentStore,
    mailer: &dyn mail::MailTransport,
    actor: &Actor,
    m: &str,
    seg: &[&str],
    query: &str,
    s: &dyn Fn(&str) -> String,
    cookie: Option<&str>,
) -> api::Resp {
    match (m, seg) {
        ("OPTIONS", _) => api::Resp { status: 204, ..Default::default() },
        // 鉴权
        ("POST", ["api", "auth", "register"]) => {
            let inv = if !s("invite_token").is_empty() { s("invite_token") } else { s("invite") };
            api::register(conn, cfg, mailer, &inv, &s("email"))
        }
        ("POST", ["api", "auth", "set-password"]) => {
            let tok = if !s("magic_token").is_empty() { s("magic_token") } else { s("token") };
            api::set_password(conn, cfg, &tok, &s("password"), &s("password2"))
        }
        ("POST", ["api", "auth", "login"]) => api::login(conn, cfg, &s("email"), &s("password")),
        ("POST", ["api", "auth", "logout"]) => api::logout(cfg),
        ("GET", ["api", "me"]) => api::me(conn, cfg, cookie),
        // 目录/文件
        ("GET", ["api", "tree"]) => catalog::tree(conn, cfg, actor),
        ("GET", ["api", "folders", fid, "nodes"]) => catalog::list_nodes(conn, cfg, actor, fid),
        ("POST", ["api", "folders"]) => {
            let parent = s("parentId");
            catalog::create_folder(conn, actor, if parent.is_empty() { None } else { Some(&parent) }, &s("name"))
        }
        ("DELETE", ["api", "folders", id]) => catalog::delete_folder(conn, actor, id, query.contains("cascade")),
        ("POST", ["api", "nodes"]) => catalog::create_node(conn, cfg, store, actor, &s("folderId"), &s("name"), &s("content")),
        ("GET", ["api", "nodes", id]) => catalog::get_node_api(conn, cfg, actor, id),
        ("PATCH", ["api", "nodes", id]) => {
            let name = s("name");
            let folder = s("folderId");
            catalog::patch_node(conn, cfg, actor, id, if name.is_empty() { None } else { Some(&name) }, if folder.is_empty() { None } else { Some(&folder) })
        }
        ("DELETE", ["api", "nodes", id]) => catalog::delete_node(conn, cfg, actor, id),
        ("POST", ["api", "nodes", id, "versions"]) => catalog::replace_version(conn, cfg, store, actor, id, &s("name"), &s("content")),
        ("POST", ["api", "nodes", id, "publish"]) => catalog::publish(conn, cfg, actor, id, &s("mode")),
        ("POST", ["api", "nodes", id, "unpublish"]) => catalog::unpublish(conn, cfg, actor, id),
        ("GET", ["api", "nodes", id, "download"]) => catalog::download(conn, cfg, store, actor, id),
        ("GET", ["api", "nodes", id, "preview"]) => catalog::preview_shell(conn, cfg, actor, id),
        ("POST", ["api", "invites"]) => {
            if !actor.admin {
                return api::Resp::err(if actor.authed { 403 } else { 401 }, "需要管理员");
            }
            let role = if query.contains("admin") { "admin" } else { "reviewer" };
            match api::create_invite(conn, cfg, role, None, 7 * 24 * 3600) {
                Ok((link, _)) => api::Resp::ok(serde_json::json!({ "ok": true, "inviteUrl": link })),
                Err(e) => api::Resp::err(500, &e),
            }
        }
        // public
        ("GET", ["p", slug]) => catalog::public_shell(conn, cfg, store, slug),
        // sbx(app 端口也兜底一份)
        ("GET", ["sbx", "preview", token]) => catalog::sbx_preview(conn, cfg, store, token),
        _ => api::Resp::err(404, "not found"),
    }
}

fn origin_allowed(cfg: &Config, origin: Option<&str>) -> bool {
    let api_origin = cfg.api_origin();
    matches!(origin, Some(o) if o == cfg.app_origin || o == api_origin)
}

/// 处理 multipart 上传(file + folderId 字段)→ 转 base64 走 create_node。
fn handle_multipart_upload(conn: &rusqlite::Connection, cfg: &Config, store: &ContentStore, actor: &Actor, content_type: &str, body: &[u8]) -> api::Resp {
    use base64::Engine;
    let boundary = match shelf_server::multipart::boundary(content_type) {
        Some(b) => b,
        None => return api::Resp::err(400, "缺 multipart boundary"),
    };
    let parts = shelf_server::multipart::parse(&boundary, body);
    let folder_id = parts.iter().find(|p| p.name == "folderId").map(|p| String::from_utf8_lossy(&p.data).to_string()).unwrap_or_default();
    let file = match parts.iter().find(|p| p.name == "file" && p.filename.is_some()) {
        Some(p) => p,
        None => return api::Resp::err(400, "缺 file 字段"),
    };
    let name = file.filename.clone().unwrap_or_else(|| "upload.bin".into());
    let b64 = base64::engine::general_purpose::STANDARD.encode(&file.data);
    catalog::create_node(conn, cfg, store, actor, &folder_id, &name, &b64)
}

fn respond(request: tiny_http::Request, resp: api::Resp, cfg: &Config) {
    let (data, ctype): (Vec<u8>, String) = match resp.raw {
        Some((bytes, ct)) => (bytes, ct),
        None => {
            let payload = if resp.body.is_null() { String::new() } else { resp.body.to_string() };
            (payload.into_bytes(), "application/json; charset=utf-8".into())
        }
    };
    let mut http = tiny_http::Response::from_data(data).with_status_code(resp.status);
    add_hdr(&mut http, "Content-Type", &ctype);
    add_hdr(&mut http, "Access-Control-Allow-Origin", &cfg.app_origin);
    add_hdr(&mut http, "Access-Control-Allow-Credentials", "true");
    add_hdr(&mut http, "Access-Control-Allow-Headers", "Content-Type, X-CSRF");
    add_hdr(&mut http, "Access-Control-Allow-Methods", "GET, POST, PATCH, DELETE, OPTIONS");
    if let Some(c) = resp.set_cookie {
        add_hdr(&mut http, "Set-Cookie", &c);
    }
    for (k, v) in resp.headers {
        add_hdr(&mut http, &k, &v);
    }
    let _ = request.respond(http);
}

/// 容错添加 header:非 ASCII / 非法值直接跳过,绝不 panic(下载文件名等由 handler 保证已 ASCII 化)。
fn add_hdr<R: std::io::Read>(resp: &mut tiny_http::Response<R>, k: &str, v: &str) {
    if let Ok(h) = tiny_http::Header::from_bytes(k.as_bytes(), v.as_bytes()) {
        resp.add_header(h);
    }
}
fn header(req: &tiny_http::Request, name: &str) -> Option<String> {
    req.headers().iter().find(|h| h.field.to_string().eq_ignore_ascii_case(name)).map(|h| h.value.as_str().to_string())
}
fn cookie_val(c: &str, name: &str) -> Option<String> {
    c.split(';').filter_map(|kv| kv.trim().split_once('=')).find(|(k, _)| *k == name).map(|(_, v)| v.to_string())
}
fn arg_value(args: &[String], flag: &str) -> Option<String> {
    args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned()
}
fn die<T>(e: String) -> T {
    eprintln!("错误: {e}");
    std::process::exit(1);
}
