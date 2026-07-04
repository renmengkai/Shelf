//! 鉴权端点处理(纯函数,便于单测)。对齐 SDD §16 /api/auth/* 与 §8 流程。

use crate::audit::{self, Event};
use crate::auth;
use crate::config::Config;
use crate::mail::{Email, MailTransport};
use serde_json::Value as JVal;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};

#[derive(Default)]
pub struct Resp {
    pub status: u16,
    pub body: Value,
    pub set_cookie: Option<String>,
    /// 原始字节响应(下载/预览产物):(bytes, content_type)。设置后优先于 body。
    pub raw: Option<(Vec<u8>, String)>,
    /// 额外响应头(如 Content-Disposition、CSP)。
    pub headers: Vec<(String, String)>,
}
impl Resp {
    pub fn ok(body: Value) -> Resp {
        Resp { status: 200, body, ..Default::default() }
    }
    pub fn err(status: u16, msg: &str) -> Resp {
        Resp { status, body: json!({ "ok": false, "error": msg }), ..Default::default() }
    }
    pub fn bytes(status: u16, data: Vec<u8>, content_type: &str, headers: Vec<(String, String)>) -> Resp {
        Resp { status, raw: Some((data, content_type.into())), headers, ..Default::default() }
    }
}

fn now() -> i64 {
    auth::now_secs()
}
fn norm_email(e: &str) -> String {
    e.trim().to_lowercase()
}

/// 建邀请(供 CLI / bootstrap 用):返回 (invite_link, raw_token)。
pub fn create_invite(
    conn: &Connection,
    cfg: &Config,
    role: &str,
    email: Option<&str>,
    ttl_secs: i64,
) -> Result<(String, String), String> {
    let (raw, hash) = auth::new_token();
    let id = auth::new_id("inv");
    let exp = now() + ttl_secs;
    conn.execute(
        "INSERT INTO invites(id, token_hash, role, email, expires_at, created_by, created_at)
         VALUES(?1,?2,?3,?4,?5,'cli',?6)",
        params![id, hash, role, email.map(norm_email), exp.to_string(), now().to_string()],
    )
    .map_err(|e| e.to_string())?;
    let link = format!("{}/register?invite={}", cfg.app_origin, raw);
    Ok((link, raw))
}

/// POST /api/auth/register —— 校验邀请 → 建 magic 挑战 → 发信。
pub fn register(
    conn: &Connection,
    cfg: &Config,
    mailer: &dyn MailTransport,
    invite_token: &str,
    email: &str,
) -> Resp {
    let email = norm_email(email);
    if !email.contains('@') {
        return Resp::err(400, "邮箱格式不正确");
    }
    let inv_hash = auth::sha256_hex(invite_token);
    let row = conn
        .query_row(
            "SELECT id, role, email, expires_at, consumed_at, revoked_at FROM invites WHERE token_hash=?1",
            params![inv_hash],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, Option<String>>(5)?,
                ))
            },
        )
        .optional()
        .unwrap_or(None);

    let (invite_id, _role, inv_email, exp, consumed, revoked) = match row {
        Some(v) => v,
        None => return Resp::err(400, "邀请无效或已过期"),
    };
    if consumed.is_some() || revoked.is_some() {
        return Resp::err(400, "邀请已被使用或已撤销");
    }
    if exp.parse::<i64>().unwrap_or(0) < now() {
        return Resp::err(400, "邀请已过期");
    }
    if let Some(bound) = inv_email {
        if bound != email {
            return Resp::err(400, "该邀请仅限指定邮箱使用");
        }
    }

    // 建 magic 挑战
    let (raw, hash) = auth::new_token();
    let cid = auth::new_id("ac");
    let cexp = now() + cfg.magic_ttl_secs;
    if let Err(e) = conn.execute(
        "INSERT INTO auth_challenges(id, invite_id, email, token_hash, purpose, expires_at, created_at)
         VALUES(?1,?2,?3,?4,'register',?5,?6)",
        params![cid, invite_id, email, hash, cexp.to_string(), now().to_string()],
    ) {
        return Resp::err(500, &format!("写入挑战失败: {e}"));
    }

    let link = format!("{}/set-password?token={}", cfg.app_origin, raw);
    let expiry = crate::mail::humanize_ttl(cfg.magic_ttl_secs);
    let subject = format!("{} · 设置登录密码", cfg.app_name);
    let mail = Email { to: &email, subject: &subject, magic_link: &link, expiry: &expiry, product_name: &cfg.app_name };
    if let Err(e) = mailer.send(&mail) {
        return Resp::err(502, &format!("邮件发送失败,请稍后重试({e})"));
    }

    let mut body = json!({ "ok": true, "message": format!("认证邮件已发送,请在 {expiry} 内点击链接设置密码") });
    if mailer.name() == "console" {
        // dev 便利:console 模式直接回带链接
        body["dev_magic_link"] = json!(link);
    }
    Resp::ok(body)
}

/// POST /api/auth/set-password —— 校验 magic → 建/复用 principal + 存哈希 → 签发 session。
pub fn set_password(conn: &Connection, cfg: &Config, magic_token: &str, pw: &str, pw2: &str) -> Resp {
    let hash = auth::sha256_hex(magic_token);
    let row = conn
        .query_row(
            "SELECT id, invite_id, email, expires_at, consumed_at FROM auth_challenges WHERE token_hash=?1",
            params![hash],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, Option<String>>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, Option<String>>(4)?,
                ))
            },
        )
        .optional()
        .unwrap_or(None);
    let (cid, invite_id, email, exp, consumed) = match row {
        Some(v) => v,
        None => return Resp::err(401, "认证链接无效"),
    };
    if consumed.is_some() {
        return Resp::err(401, "认证链接已使用");
    }
    if exp.parse::<i64>().unwrap_or(0) < now() {
        return Resp::err(401, "认证链接已过期,请让管理员重发邀请");
    }
    if let Err(e) = auth::password_policy(pw, pw2, &email) {
        return Resp::err(400, &e);
    }

    let pwhash = match auth::hash_password(pw) {
        Ok(h) => h,
        Err(e) => return Resp::err(500, &format!("哈希失败: {e}")),
    };

    // 邀请角色
    let role: String = invite_id
        .as_ref()
        .and_then(|iid| {
            conn.query_row("SELECT role FROM invites WHERE id=?1", params![iid], |r| r.get::<_, String>(0))
                .optional()
                .ok()
                .flatten()
        })
        .unwrap_or_else(|| "reviewer".into());

    // 建/复用 principal
    let existing: Option<(String, i64)> = conn
        .query_row(
            "SELECT id, auth_version FROM principals WHERE email=?1",
            params![email],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)),
        )
        .optional()
        .unwrap_or(None);

    let (pid, av) = match existing {
        Some((pid, av)) => {
            // 改密 → bump auth_version(PWD-6)
            let nav = av + 1;
            let _ = conn.execute(
                "UPDATE principals SET password_hash=?1, password_set_at=?2, auth_version=?3, status='active' WHERE id=?4",
                params![pwhash, now().to_string(), nav, pid],
            );
            (pid, nav)
        }
        None => {
            let pid = auth::new_id("prc");
            if let Err(e) = conn.execute(
                "INSERT INTO principals(id, provider, subject, email, password_hash, password_set_at, role, auth_version, status, created_at)
                 VALUES(?1,'email',?2,?2,?3,?4,?5,1,'active',?6)",
                params![pid, email, pwhash, now().to_string(), role, now().to_string()],
            ) {
                return Resp::err(500, &format!("创建账号失败: {e}"));
            }
            (pid, 1)
        }
    };

    // 消费挑战 + 邀请
    let _ = conn.execute("UPDATE auth_challenges SET consumed_at=?1 WHERE id=?2", params![now().to_string(), cid]);
    if let Some(iid) = invite_id {
        let _ = conn.execute(
            "UPDATE invites SET consumed_at=?1, consumed_by=?2 WHERE id=?3 AND consumed_at IS NULL",
            params![now().to_string(), pid, iid],
        );
    }

    audit::record(conn, audit::dir_for(&cfg.db_path).as_deref(), &Event { event_type: "auth.set_password", actor_id: Some(&pid), target_type: Some("principal"), target_id: Some(&pid), result: "ok", metadata: json!({ "role": role }) });
    let token = auth::issue_session(&pid, av, cfg.session_ttl_secs, &cfg.signing_key);
    Resp { status: 200, body: json!({ "ok": true, "email": email, "role": role }), set_cookie: Some(cookie(cfg, &token)), ..Default::default() }
}

/// POST /api/auth/login —— 邮箱 + 密码(回访)。
pub fn login(conn: &Connection, cfg: &Config, email: &str, pw: &str) -> Resp {
    let email = norm_email(email);
    let row: Option<(String, i64, String, String)> = conn
        .query_row(
            "SELECT id, auth_version, role, COALESCE(password_hash,'') FROM principals WHERE email=?1 AND status='active'",
            params![email],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()
        .unwrap_or(None);

    // 统一失败文案(PWD-4:不区分"邮箱不存在/密码错")
    let dir = audit::dir_for(&cfg.db_path);
    let (pid, av, role, pwhash) = match row {
        Some(v) => v,
        None => {
            audit::record(conn, dir.as_deref(), &Event { event_type: "auth.login", actor_id: None, target_type: Some("email"), target_id: Some(&email), result: "denied", metadata: JVal::Null });
            return Resp::err(401, "邮箱或密码错误");
        }
    };
    if pwhash.is_empty() || !auth::verify_password(pw, &pwhash) {
        audit::record(conn, dir.as_deref(), &Event { event_type: "auth.login", actor_id: Some(&pid), target_type: Some("principal"), target_id: Some(&pid), result: "denied", metadata: JVal::Null });
        return Resp::err(401, "邮箱或密码错误");
    }
    audit::record(conn, dir.as_deref(), &Event { event_type: "auth.login", actor_id: Some(&pid), target_type: Some("principal"), target_id: Some(&pid), result: "ok", metadata: JVal::Null });
    let token = auth::issue_session(&pid, av, cfg.session_ttl_secs, &cfg.signing_key);
    Resp { status: 200, body: json!({ "ok": true, "email": email, "role": role }), set_cookie: Some(cookie(cfg, &token)), ..Default::default() }
}

/// GET /api/me —— 仅供前端控件显隐,非授权依据。
pub fn me(conn: &Connection, cfg: &Config, session: Option<&str>) -> Resp {
    let token = match session {
        Some(t) if !t.is_empty() => t,
        _ => return Resp::err(401, "未认证"),
    };
    let (pid, av) = match auth::verify_session(token, &cfg.signing_key) {
        Some(v) => v,
        None => return Resp::err(401, "会话无效或已过期"),
    };
    let row: Option<(String, String, i64)> = conn
        .query_row(
            "SELECT email, role, auth_version FROM principals WHERE id=?1 AND status='active'",
            params![pid],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .unwrap_or(None);
    match row {
        Some((email, role, cur_av)) if cur_av == av => {
            Resp::ok(json!({ "email": email, "role": role, "csrf": auth::csrf_token(&pid, &cfg.signing_key) }))
        }
        _ => Resp::err(401, "会话已失效"), // auth_version 不匹配 → 即时撤权
    }
}

pub fn logout(cfg: &Config) -> Resp {
    Resp {
        status: 200,
        body: json!({ "ok": true }),
        set_cookie: Some(format!(
            "shelf_session=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0{}",
            if cfg.app_origin.starts_with("https") { "; Secure" } else { "" }
        )),
        ..Default::default()
    }
}

fn cookie(cfg: &Config, token: &str) -> String {
    format!(
        "shelf_session={token}; HttpOnly; SameSite=Lax; Path=/; Max-Age={}{}",
        cfg.session_ttl_secs,
        if cfg.app_origin.starts_with("https") { "; Secure" } else { "" }
    )
}
