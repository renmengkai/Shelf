//! 鉴权原语:argon2id 密码、随机 token、HMAC 签名会话、时间戳。

use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use base64::Engine;
use hmac::{Hmac, Mac};
use rand::RngCore;
use sha2::{Digest, Sha256};

type HmacSha256 = Hmac<Sha256>;

pub fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}

pub fn new_id(prefix: &str) -> String {
    let mut b = [0u8; 9];
    rand::thread_rng().fill_bytes(&mut b);
    format!("{prefix}_{}", hex::encode(b))
}

/// 生成随机 token,返回 (明文, sha256 哈希十六进制)。只存哈希。
pub fn new_token() -> (String, String) {
    let mut b = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut b);
    let raw = hex::encode(b);
    let hash = sha256_hex(&raw);
    (raw, hash)
}

pub fn sha256_hex(s: &str) -> String {
    let mut h = Sha256::new();
    h.update(s.as_bytes());
    hex::encode(h.finalize())
}

// ---- 密码(argon2id,PWD-1)----
pub fn hash_password(pw: &str) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(pw.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| e.to_string())
}

pub fn verify_password(pw: &str, stored: &str) -> bool {
    match PasswordHash::new(stored) {
        Ok(parsed) => Argon2::default().verify_password(pw.as_bytes(), &parsed).is_ok(),
        Err(_) => false,
    }
}

/// PWD-2/PWD-3:两次一致 + ≥10 位 + 拒纯数字/全同字符/与邮箱本地部分相同。
pub fn password_policy(pw: &str, pw2: &str, email: &str) -> Result<(), String> {
    if pw != pw2 {
        return Err("两次输入不一致".into());
    }
    if pw.chars().count() < 10 {
        return Err("密码至少 10 位".into());
    }
    if pw.chars().all(|c| c.is_ascii_digit()) {
        return Err("密码不能为纯数字".into());
    }
    if pw.chars().collect::<std::collections::HashSet<_>>().len() <= 1 {
        return Err("密码不能全为相同字符".into());
    }
    if let Some(local) = email.split('@').next() {
        if !local.is_empty() && pw.eq_ignore_ascii_case(local) {
            return Err("密码不能与邮箱名相同".into());
        }
    }
    Ok(())
}

// ---- 会话(HMAC-SHA256 签名 token:base64(payload).hex(sig))----
/// 签发会话 token,内含到期时间。
pub fn issue_session(principal_id: &str, auth_version: i64, ttl_secs: i64, key: &str) -> String {
    let exp = now_secs() + ttl_secs;
    let payload = format!("{principal_id}|{auth_version}|{exp}");
    let b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(payload.as_bytes());
    let sig = hmac_hex(key, &b64);
    format!("{b64}.{sig}")
}

/// 校验会话 token,返回 (principal_id, auth_version)。
pub fn verify_session(token: &str, key: &str) -> Option<(String, i64)> {
    let (b64, sig) = token.split_once('.')?;
    if hmac_hex(key, b64) != sig {
        return None;
    }
    let raw = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(b64).ok()?;
    let payload = String::from_utf8(raw).ok()?;
    let mut it = payload.split('|');
    let pid = it.next()?.to_string();
    let av: i64 = it.next()?.parse().ok()?;
    let exp: i64 = it.next()?.parse().ok()?;
    if now_secs() > exp {
        return None;
    }
    Some((pid, av))
}

fn hmac_hex(key: &str, msg: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(key.as_bytes()).expect("hmac key");
    mac.update(msg.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

/// CSRF token(双提交):与 principal 绑定,前端从 /api/me 取,mutation 用 X-CSRF 回带(§15 M-5)。
pub fn csrf_token(principal_id: &str, key: &str) -> String {
    hmac_hex(key, &format!("csrf:{principal_id}"))
}
