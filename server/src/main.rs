//! CLI + HTTP 服务(app origin :PORT + sandbox origin :PORT+1)。
//! 默认启动服务;子命令:up | import | down

use shelf_server::catalog::{self, Actor};
use shelf_server::{api, auth, config::Config, content_store::ContentStore, db, mail};
use rand::RngCore;
use rusqlite::params;
use std::io::{self, IsTerminal, Write};
use std::path::Path;
use std::process::{Command, Stdio};

struct LoadedConfig {
    cfg: Config,
    env_path: std::path::PathBuf,
}

fn load_config() -> Result<LoadedConfig, String> {
    let explicit_toml = std::env::var("SHELF_CONFIG").ok();
    let toml_path = explicit_toml.clone().unwrap_or_else(|| "shelf.toml".into());
    let toml_path = std::path::PathBuf::from(toml_path);
    let env_path = toml_path.parent().unwrap_or(Path::new(".")).join(".env");
    if env_path.exists() {
        let _ = dotenvy::from_path(&env_path);
    } else if explicit_toml.is_none() {
        let _ = dotenvy::dotenv();
    }
    let toml_text = std::fs::read_to_string(&toml_path).unwrap_or_default();
    let cfg = Config::from_parts(&toml_text, |k| std::env::var(k).ok())?;
    Ok(LoadedConfig { cfg, env_path })
}

fn content_root(cfg: &Config) -> std::path::PathBuf {
    Path::new(&cfg.db_path).parent().unwrap_or(Path::new(".shelf")).to_path_buf()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().skip(1).any(|arg| arg == "--help" || arg == "-h") {
        print_help();
        return;
    }
    let cmd = args.get(1).filter(|s| !s.starts_with("--")).map(|s| s.as_str()).unwrap_or("");
    let loaded = match load_config() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("配置错误: {e}");
            std::process::exit(1);
        }
    };
    let cfg = loaded.cfg;

    match cmd {
        "help" => print_help(),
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
        "up" => {
            let tunnel = arg_value(&args, "--mode").as_deref() == Some("tunnel");
            up(cfg, tunnel, &loaded.env_path);
        }
        "down" => {
            let purge = args.iter().any(|a| a == "--purge");
            if purge && arg_value(&args, "--confirm").as_deref() != Some("PURGE") {
                eprintln!("--purge 会删除本地数据(高危),需附 --confirm PURGE");
                std::process::exit(1);
            }
            let stopped = stop_background(&content_root(&cfg)).unwrap_or_else(die);
            match shelf_server::tunnel::down(purge, &content_root(&cfg)) {
                Ok(_) => {
                    if stopped {
                        println!("已停止后台 shelf 服务");
                    }
                    println!("已清理隧道{}", if purge { " + 数据(--purge)" } else { "(数据保留)" });
                }
                Err(e) => die(e),
            }
        }
        "" => {
            let tunnel = arg_value(&args, "--mode").as_deref() == Some("tunnel");
            serve(cfg, tunnel, &loaded.env_path);
        }
        _ => {
            print_help();
        }
    }
}

fn print_help() {
    println!(
        "用法:\n  shelf\n  shelf --mode tunnel\n  shelf up [--mode tunnel]\n  shelf import <目录> [--folder <folder_id>]\n  shelf down [--purge --confirm PURGE]\n  shelf --help | -h\n\n说明:\n  不带子命令时前台启动服务;up 后台启动服务;down 停止后台服务。缺少配置会交互式补全。"
    );
}

fn up(mut cfg: Config, tunnel: bool, env_path: &Path) {
    if let Err(e) = ensure_startup_config(&mut cfg, env_path) {
        eprintln!("配置补全失败: {e}");
        std::process::exit(1);
    }
    if let Err(e) = cfg.validate() {
        eprintln!("配置校验失败(§25 AUTH-2/EMAIL-4): {e}");
        std::process::exit(1);
    }
    let root = content_root(&cfg);
    let _ = ContentStore::new(&root).unwrap_or_else(die);
    if let Some(pid) = read_pid(&root) {
        if process_alive(pid) {
            println!("后台 shelf 服务已在运行:pid={pid}");
            println!("日志: {}", log_path(&root).display());
            return;
        }
        let _ = std::fs::remove_file(pid_path(&root));
    }

    let exe = std::env::current_exe().unwrap_or_else(die);
    let log_path = log_path(&root);
    let log = std::fs::OpenOptions::new().create(true).append(true).open(&log_path).unwrap_or_else(die);
    let err = log.try_clone().unwrap_or_else(die);
    let mut child = Command::new(exe);
    if tunnel {
        child.args(["--mode", "tunnel"]);
    }
    let child = child.stdin(Stdio::null()).stdout(Stdio::from(log)).stderr(Stdio::from(err)).spawn().unwrap_or_else(die);
    let pid = child.id();
    std::fs::write(pid_path(&root), pid.to_string()).unwrap_or_else(die);
    println!("后台 shelf 服务已启动:pid={pid}");
    println!("门户: {}", cfg.app_origin);
    println!("日志: {}", log_path.display());
    println!("停止: shelf down");
}

fn serve(mut cfg: Config, tunnel: bool, env_path: &Path) {
    if let Err(e) = ensure_startup_config(&mut cfg, env_path) {
        eprintln!("配置补全失败: {e}");
        std::process::exit(1);
    }
    if let Err(e) = cfg.validate() {
        eprintln!("配置校验失败(§25 AUTH-2/EMAIL-4): {e}");
        std::process::exit(1);
    }
    let root = content_root(&cfg);
    let _ = ContentStore::new(&root);
    let conn = db::open(&cfg.db_path).unwrap_or_else(die); // 确保 schema 就位
    let store = ContentStore::new(&root).unwrap_or_else(die);
    let mailer = mail::build(&cfg.mail).unwrap_or_else(die);
    let addr = format!("{}:{}", cfg.bind, cfg.port);
    let server = tiny_http::Server::http(&addr).unwrap_or_else(|e| {
        eprintln!("无法监听 {addr}: {e}");
        std::process::exit(1);
    });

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
    println!("shelf-server 已启动:app http://{addr} · sbx http://{}:{}", cfg.bind, cfg.sbx_port());
    println!("  transport={} · app_origin={}", mailer.name(), cfg.app_origin);
    print_startup_link(&conn, &cfg);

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

fn pid_path(root: &Path) -> std::path::PathBuf {
    root.join("shelf.pid")
}

fn log_path(root: &Path) -> std::path::PathBuf {
    root.join("shelf.log")
}

fn read_pid(root: &Path) -> Option<u32> {
    std::fs::read_to_string(pid_path(root)).ok()?.trim().parse::<u32>().ok()
}

fn process_alive(pid: u32) -> bool {
    Command::new("kill").arg("-0").arg(pid.to_string()).status().map(|s| s.success()).unwrap_or(false)
}

fn stop_background(root: &Path) -> Result<bool, String> {
    let pid = match read_pid(root) {
        Some(pid) => pid,
        None => return Ok(false),
    };
    if process_alive(pid) {
        let status = Command::new("kill").arg(pid.to_string()).status().map_err(|e| format!("停止后台进程失败:{e}"))?;
        if !status.success() && process_alive(pid) {
            return Err(format!("停止后台进程失败:pid={pid}"));
        }
        for _ in 0..30 {
            if !process_alive(pid) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
    let _ = std::fs::remove_file(pid_path(root));
    Ok(true)
}

fn ensure_startup_config(cfg: &mut Config, env_path: &Path) -> Result<(), String> {
    if cfg.signing_key == "insecure-signing-key-change-me" || cfg.signing_key.trim().len() < 32 {
        let key = random_secret_hex();
        upsert_env(env_path, "SHELF_SIGNING_KEY", &key)?;
        cfg.signing_key = key;
        if std::env::var("SHELF_SBX_KEY").ok().filter(|v| !v.trim().is_empty()).is_none() {
            cfg.sbx_key = format!("{}:sbx", cfg.signing_key);
        }
        println!("已自动生成 SHELF_SIGNING_KEY 并写入 {}", env_path.display());
    }

    if cfg.mail.transport == "console" || !matches!(cfg.mail.transport.as_str(), "resend" | "smtp" | "aliyun_directmail") {
        let transport = prompt_required("邮件发送方式(resend/smtp/aliyun_directmail)", Some("resend"))?;
        cfg.mail.transport = transport;
        upsert_env(env_path, "SHELF_MAIL_TRANSPORT", &cfg.mail.transport)?;
    }

    match cfg.mail.transport.as_str() {
        "resend" => {
            ensure_from_address(cfg, env_path, "Resend 发信地址(需已验证域名)")?;
            if is_missing_value(cfg.mail.resend_api_key.as_deref(), &["re_your_api_key_here"]) {
                let key = prompt_required("RESEND_API_KEY", None)?;
                upsert_env(env_path, "RESEND_API_KEY", &key)?;
                cfg.mail.resend_api_key = Some(key);
            }
        }
        "smtp" => {
            if cfg.mail.smtp_host.as_deref().unwrap_or("").trim().is_empty() {
                let value = prompt_required("SMTP host", None)?;
                upsert_env(env_path, "SHELF_SMTP_HOST", &value)?;
                cfg.mail.smtp_host = Some(value);
            }
            if cfg.mail.smtp_port.is_none() {
                let value = prompt_required("SMTP port", Some("465"))?;
                let port = value.parse::<u16>().map_err(|_| "SMTP port 必须是 1-65535 的数字".to_string())?;
                upsert_env(env_path, "SHELF_SMTP_PORT", &value)?;
                cfg.mail.smtp_port = Some(port);
            }
            if cfg.mail.smtp_tls.as_deref().unwrap_or("").trim().is_empty() {
                let value = prompt_required("SMTP TLS(ssl/starttls)", Some("ssl"))?;
                upsert_env(env_path, "SHELF_SMTP_TLS", &value)?;
                cfg.mail.smtp_tls = Some(value);
            }
            if cfg.mail.smtp_username.as_deref().unwrap_or("").trim().is_empty() {
                let value = prompt_required("SMTP username", None)?;
                upsert_env(env_path, "SHELF_SMTP_USERNAME", &value)?;
                cfg.mail.smtp_username = Some(value);
            }
            ensure_from_address(cfg, env_path, "SMTP 发信地址")?;
            if is_missing_value(cfg.mail.smtp_password.as_deref(), &["your_smtp_authcode"]) {
                let value = prompt_required("SHELF_SMTP_PASSWORD", None)?;
                upsert_env(env_path, "SHELF_SMTP_PASSWORD", &value)?;
                cfg.mail.smtp_password = Some(value);
            }
        }
        "aliyun_directmail" => {
            ensure_from_address(cfg, env_path, "阿里云 DirectMail 发信地址")?;
            if cfg.mail.dm_region.as_deref().unwrap_or("").trim().is_empty() {
                let value = prompt_required("ALIYUN_DM_REGION", Some("cn-hangzhou"))?;
                upsert_env(env_path, "ALIYUN_DM_REGION", &value)?;
                cfg.mail.dm_region = Some(value);
            }
            if is_missing_value(cfg.mail.dm_key_id.as_deref(), &["LTAI_xxx"]) {
                let value = prompt_required("ALIYUN_DM_ACCESS_KEY_ID", None)?;
                upsert_env(env_path, "ALIYUN_DM_ACCESS_KEY_ID", &value)?;
                cfg.mail.dm_key_id = Some(value);
            }
            if is_missing_value(cfg.mail.dm_key_secret.as_deref(), &["xxx"]) {
                let value = prompt_required("ALIYUN_DM_ACCESS_KEY_SECRET", None)?;
                upsert_env(env_path, "ALIYUN_DM_ACCESS_KEY_SECRET", &value)?;
                cfg.mail.dm_key_secret = Some(value);
            }
        }
        _ => {}
    }
    Ok(())
}

fn is_missing_value(value: Option<&str>, placeholders: &[&str]) -> bool {
    let value = value.unwrap_or("").trim();
    value.is_empty() || placeholders.iter().any(|p| value == *p)
}

fn ensure_from_address(cfg: &mut Config, env_path: &Path, label: &str) -> Result<(), String> {
    let current = cfg.mail.from_address.trim();
    if current.is_empty() || current == "no-reply@example.com" {
        let value = prompt_required(label, None)?;
        upsert_env(env_path, "SHELF_MAIL_FROM_ADDRESS", &value)?;
        cfg.mail.from_address = value;
    }
    Ok(())
}

fn prompt_required(label: &str, default: Option<&str>) -> Result<String, String> {
    if !io::stdin().is_terminal() {
        return Err(format!("缺少 {label},且当前不是交互式终端;请在 .env 中设置后重试"));
    }
    loop {
        match default {
            Some(d) => print!("{label} [{d}]: "),
            None => print!("{label}: "),
        }
        io::stdout().flush().map_err(|e| e.to_string())?;
        let mut input = String::new();
        io::stdin().read_line(&mut input).map_err(|e| e.to_string())?;
        let value = input.trim().to_string();
        if !value.is_empty() {
            return Ok(value);
        }
        if let Some(d) = default {
            return Ok(d.to_string());
        }
        println!("  不能为空。");
    }
}

fn random_secret_hex() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

fn upsert_env(path: &Path, key: &str, value: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("创建 {} 失败:{e}", parent.display()))?;
    }
    let rendered = format!("{key}={}\n", quote_env_value(value));
    let old = std::fs::read_to_string(path).unwrap_or_default();
    let mut found = false;
    let mut out = String::new();
    for line in old.lines() {
        let trimmed = line.trim_start();
        let is_key = trimmed.starts_with(&format!("{key}=")) || trimmed.starts_with(&format!("export {key}="));
        if is_key {
            out.push_str(&rendered);
            found = true;
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    if !found {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(&rendered);
    }
    std::fs::write(path, out).map_err(|e| format!("写入 {} 失败:{e}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

fn quote_env_value(value: &str) -> String {
    let escaped = value.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n");
    format!("\"{escaped}\"")
}

fn print_startup_link(conn: &rusqlite::Connection, cfg: &Config) {
    let principals: i64 = conn.query_row("SELECT COUNT(*) FROM principals", [], |r| r.get(0)).unwrap_or(0);
    if principals == 0 {
        let _ = conn.execute(
            "UPDATE invites SET revoked_at=?1 WHERE role='admin' AND consumed_at IS NULL AND revoked_at IS NULL",
            params![auth::now_secs().to_string()],
        );
        match api::create_invite(conn, cfg, "admin", None, 7 * 24 * 3600) {
            Ok((link, _)) => {
                println!("  尚未初始化管理员账号。请打开首个管理员邀请链接(7 天有效):");
                println!("  {link}");
            }
            Err(e) => eprintln!("  创建首个管理员邀请失败:{e}"),
        }
    } else {
        println!("  首页: {}", cfg.app_origin);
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
fn die<T, E: std::fmt::Display>(e: E) -> T {
    eprintln!("错误: {e}");
    std::process::exit(1);
}
