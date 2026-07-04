//! 端到端鉴权流程测试(不起 HTTP,直接调 api 纯函数)。

use shelf_server::api;
use shelf_server::config::Config;
use shelf_server::db;
use shelf_server::mail::{Email, MailTransport};
use std::sync::Mutex;

/// 捕获 magic 链接的测试 transport(name 报 console 以复用 dev 分支)。
struct Capture {
    link: Mutex<Option<String>>,
}
impl MailTransport for Capture {
    fn send(&self, e: &Email) -> Result<(), String> {
        *self.link.lock().unwrap() = Some(e.magic_link.to_string());
        Ok(())
    }
    fn name(&self) -> &str {
        "console"
    }
}

fn cfg() -> Config {
    Config::from_parts("[mail]\ntransport = 'console'\n", |_| None).unwrap()
}

fn token_from(link: &str, key: &str) -> String {
    link.split(&format!("{key}=")).nth(1).unwrap().split('&').next().unwrap().to_string()
}
fn session_from(set_cookie: &str) -> String {
    set_cookie.split("shelf_session=").nth(1).unwrap().split(';').next().unwrap().to_string()
}

fn register_and_set(conn: &rusqlite::Connection, cfg: &Config, email: &str, role: &str, pw: &str) -> String {
    let (invite_link, _) = api::create_invite(conn, cfg, role, None, 3600).unwrap();
    let invite = token_from(&invite_link, "invite");
    let cap = Capture { link: Mutex::new(None) };
    let r = api::register(conn, cfg, &cap, &invite, email);
    assert_eq!(r.status, 200, "register 应 200: {:?}", r.body);
    let magic = token_from(cap.link.lock().unwrap().as_ref().unwrap(), "token");
    let sp = api::set_password(conn, cfg, &magic, pw, pw);
    assert_eq!(sp.status, 200, "set-password 应 200: {:?}", sp.body);
    session_from(sp.set_cookie.as_ref().unwrap())
}

#[test]
fn full_flow_register_setpw_login_me() {
    let conn = db::open_memory();
    let cfg = cfg();
    let session = register_and_set(&conn, &cfg, "reviewer@x.com", "reviewer", "correct-horse-1");

    // /api/me 带会话 → 200 reviewer
    let me = api::me(&conn, &cfg, Some(&session));
    assert_eq!(me.status, 200);
    assert_eq!(me.body["role"], "reviewer");
    assert_eq!(me.body["email"], "reviewer@x.com");

    // 无会话 → 401
    assert_eq!(api::me(&conn, &cfg, None).status, 401);

    // 回访:错密码 401,对密码 200
    assert_eq!(api::login(&conn, &cfg, "reviewer@x.com", "wrong").status, 401);
    let ok = api::login(&conn, &cfg, "reviewer@x.com", "correct-horse-1");
    assert_eq!(ok.status, 200);
    assert!(ok.set_cookie.is_some());
}

#[test]
fn admin_invite_yields_admin_role() {
    let conn = db::open_memory();
    let cfg = cfg();
    let session = register_and_set(&conn, &cfg, "admin@x.com", "admin", "admin-pass-xyz");
    let me = api::me(&conn, &cfg, Some(&session));
    assert_eq!(me.body["role"], "admin");
}

#[test]
fn invalid_invite_and_password_policy() {
    let conn = db::open_memory();
    let cfg = cfg();
    let cap = Capture { link: Mutex::new(None) };
    // 假邀请 → 400
    assert_eq!(api::register(&conn, &cfg, &cap, "deadbeef", "a@b.com").status, 400);

    // 有效邀请但两次密码不一致 → 400
    let (link, _) = api::create_invite(&conn, &cfg, "reviewer", None, 3600).unwrap();
    let invite = token_from(&link, "invite");
    api::register(&conn, &cfg, &cap, &invite, "a@b.com");
    let magic = token_from(cap.link.lock().unwrap().as_ref().unwrap(), "token");
    let mism = api::set_password(&conn, &cfg, &magic, "abcdefghij", "different99");
    assert_eq!(mism.status, 400);
    // 太短 → 400
    let short = api::set_password(&conn, &cfg, &magic, "short", "short");
    assert_eq!(short.status, 400);
}

#[test]
fn invite_is_single_use() {
    let conn = db::open_memory();
    let cfg = cfg();
    let (link, _) = api::create_invite(&conn, &cfg, "reviewer", None, 3600).unwrap();
    let invite = token_from(&link, "invite");
    let cap = Capture { link: Mutex::new(None) };
    api::register(&conn, &cfg, &cap, &invite, "u@x.com");
    let magic = token_from(cap.link.lock().unwrap().as_ref().unwrap(), "token");
    api::set_password(&conn, &cfg, &magic, "correct-horse-1", "correct-horse-1");
    // 同一 magic token 再次设密码 → 401(已消费)
    let again = api::set_password(&conn, &cfg, &magic, "correct-horse-1", "correct-horse-1");
    assert_eq!(again.status, 401);
}

#[test]
fn resetting_password_bumps_auth_version_and_revokes_old_session() {
    let conn = db::open_memory();
    let cfg = cfg();
    let old_session = register_and_set(&conn, &cfg, "user@x.com", "reviewer", "first-pass-123");
    assert_eq!(api::me(&conn, &cfg, Some(&old_session)).status, 200);

    // admin 重发邀请 → 重走 magic 覆盖密码(PWD-6 bump auth_version)
    let _new_session = register_and_set(&conn, &cfg, "user@x.com", "reviewer", "second-pass-456");

    // 旧会话(auth_version 过期)→ 即时失效
    assert_eq!(api::me(&conn, &cfg, Some(&old_session)).status, 401);
    // 新密码可登录,旧密码不行
    assert_eq!(api::login(&conn, &cfg, "user@x.com", "second-pass-456").status, 200);
    assert_eq!(api::login(&conn, &cfg, "user@x.com", "first-pass-123").status, 401);
}
