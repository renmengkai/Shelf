//! signed 预览 URL(SDD §14 / §25.8 TOKEN / §25.9 REVOKE)。
//! token = base64url(payload_json).hmac_sha256_hex(sbx_key)。TTL≤60s。

use base64::Engine;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewClaims {
    pub node_id: String,
    pub version_id: String,
    pub blob_sha: String,
    pub preview_sha: String,
    pub visibility_version: i64,
    pub purpose: String, // "preview"
    pub viewer: Option<String>,
    pub viewer_auth_version: Option<i64>,
    pub public_slug: Option<String>,
    pub public_mode: Option<String>,
    pub exp: i64,
    pub nonce: String,
}

pub const TTL_SECS: i64 = 60; // TOKEN-4

fn hmac_hex(key: &str, msg: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(key.as_bytes()).unwrap();
    mac.update(msg.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

pub fn issue(sbx_key: &str, claims: &PreviewClaims) -> String {
    let json = serde_json::to_string(claims).unwrap();
    let b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(json.as_bytes());
    let sig = hmac_hex(sbx_key, &b64);
    format!("{b64}.{sig}")
}

/// 校验签名 + 未过期 + purpose;返回 claims(进一步的 DB 校验由调用方做:SR-3..7)。
pub fn parse_verify(sbx_key: &str, token: &str, now: i64) -> Option<PreviewClaims> {
    let (b64, sig) = token.split_once('.')?;
    if hmac_hex(sbx_key, b64) != sig {
        return None;
    }
    let raw = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(b64).ok()?;
    let claims: PreviewClaims = serde_json::from_slice(&raw).ok()?;
    if claims.purpose != "preview" {
        return None; // SR-2
    }
    if now > claims.exp {
        return None; // SR-1
    }
    Some(claims)
}

pub fn nonce() -> String {
    use rand::RngCore;
    let mut b = [0u8; 8];
    rand::thread_rng().fill_bytes(&mut b);
    hex::encode(b)
}
