//! 前端 SPA 静态资源:构建期把 `web/dist` 整个嵌入二进制(rust-embed),使发行物为**单文件**——
//! 一个 `shelf` 可执行文件即同时托管 app API + 前端 SPA(不再需要 Vite / 单独静态服务器)。
//!
//! app origin(:PORT)上非 `api/`、`p/`、`sbx/` 的 GET 路由全部由此服务;未命中的**非资源路径**
//! 回退 `index.html`,交给前端做客户端路由(如 /register、/set-password)。
//! debug 构建下 rust-embed 从磁盘 `../web/dist` 读取(改前端即时生效);release 构建则真正嵌入。

use crate::api::Resp;
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "../web/dist/"]
struct WebAssets;

/// 按扩展名给 Content-Type;未知类型退到 octet-stream(浏览器不会误当脚本执行)。
fn content_type(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" | "map" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "wasm" => "application/wasm",
        "txt" => "text/plain; charset=utf-8",
        "webmanifest" => "application/manifest+json",
        _ => "application/octet-stream",
    }
}

fn body(data: Vec<u8>, ct: &str, cache: &str) -> Resp {
    Resp::bytes(200, data, ct, vec![("Cache-Control".into(), cache.into())])
}

/// 服务一个前端资源路径(已去掉 query)。命中即回原文件;未命中且看起来不是资源 → index.html(SPA 回退)。
pub fn serve(req_path: &str) -> Resp {
    let clean = req_path.trim_start_matches('/');
    let clean = if clean.is_empty() { "index.html" } else { clean };

    if let Some(file) = WebAssets::get(clean) {
        // Vite 产物 assets/name.<hash>.ext 带内容哈希,可长缓存;其余(index.html 等)不缓存。
        let cache = if clean.starts_with("assets/") { "public, max-age=31536000, immutable" } else { "no-cache" };
        return body(file.data.into_owned(), content_type(clean), cache);
    }

    // 带扩展名却未命中 = 真缺资源(缺失的 js/图片),别伪装成 200 html。
    if clean.contains('.') && !clean.ends_with(".html") {
        return Resp::err(404, "not found");
    }

    match WebAssets::get("index.html") {
        Some(file) => body(file.data.into_owned(), "text/html; charset=utf-8", "no-cache"),
        None => Resp::err(500, "前端资源未嵌入:发行前请先 `cd web && npm run build` 再编译后端"),
    }
}
