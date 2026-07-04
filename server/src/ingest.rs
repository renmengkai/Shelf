//! 摄入:magic-bytes 定真实类型(不认扩展名)→ normalized_type + mime + preview_status,
//! 并为可预览类型生成**安全预览产物**(转义/净化后的 HTML 或原图字节)。SDD §13.2 / SAN-*。

pub const MAX_BLOB_BYTES: usize = 25 * 1024 * 1024; // 单文件上限(IMPORT-7)

#[derive(Debug, Clone)]
pub struct Ingested {
    pub normalized_type: String, // pdf|md|txt|json|csv|image|video|office
    pub mime: String,
    pub preview_status: String,  // ready|download_only|unsupported|unsafe
    /// 预览产物字节(sbx 提供);None 表示无预览。
    pub preview: Option<Vec<u8>>,
    pub preview_content_type: String, // text/html | image/png ...
}

fn ext_of(name: &str) -> String {
    name.rsplit('.').next().unwrap_or("").to_lowercase()
}

fn is_text(bytes: &[u8]) -> bool {
    // 无 NUL 且是合法 UTF-8 即视作文本
    !bytes.contains(&0) && std::str::from_utf8(bytes).is_ok()
}

/// 由内容(magic-bytes 优先)+ 文件名(仅文本子类型的 hint)判定类型并生成预览。
pub fn ingest(name: &str, bytes: &[u8]) -> Ingested {
    // 1) 二进制 magic-bytes 优先
    if bytes.starts_with(b"%PDF") {
        // PDF:预览产物 = PDF 字节本身,sbx 以 application/pdf 在沙箱 iframe 内由浏览器渲染
        return Ingested { normalized_type: "pdf".into(), mime: "application/pdf".into(), preview_status: "ready".into(), preview: Some(bytes.to_vec()), preview_content_type: "application/pdf".into() };
    }
    if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47]) {
        return image(bytes, "image/png");
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return image(bytes, "image/jpeg");
    }
    if bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return image(bytes, "image/webp");
    }
    if bytes.starts_with(b"GIF8") {
        return image(bytes, "image/gif");
    }
    if bytes.len() > 11 && &bytes[4..8] == b"ftyp" {
        // video:ffmpeg 抽封面帧作预览;失败(无 ffmpeg 等)→ unsupported
        let ext = ext_of(name);
        let ext = if ext.is_empty() { "mp4".to_string() } else { ext };
        return match crate::convert::video_poster(bytes, &ext) {
            Some(jpg) => Ingested { normalized_type: "video".into(), mime: "video/mp4".into(), preview_status: "ready".into(), preview: Some(jpg), preview_content_type: "image/jpeg".into() },
            None => Ingested { normalized_type: "video".into(), mime: "video/mp4".into(), preview_status: "unsupported".into(), preview: None, preview_content_type: String::new() },
        };
    }
    if bytes.starts_with(&[0x50, 0x4B, 0x03, 0x04]) {
        // zip 容器(docx/xlsx/pptx)→ LibreOffice 转 PDF 预览;失败 → download_only
        let ext = ext_of(name);
        let ext = if ext.is_empty() { "docx".to_string() } else { ext };
        return match crate::convert::office_to_pdf(bytes, &ext) {
            Some(pdf) => Ingested { normalized_type: "office".into(), mime: "application/octet-stream".into(), preview_status: "ready".into(), preview: Some(pdf), preview_content_type: "application/pdf".into() },
            None => dl("office", "application/octet-stream"),
        };
    }

    // 2) 文本子类型(无 magic)按扩展名 hint,但必须确为 UTF-8 文本
    if is_text(bytes) {
        let text = std::str::from_utf8(bytes).unwrap_or("");
        return match ext_of(name).as_str() {
            "md" | "markdown" => ready_html("md", "text/markdown", render_md(text)),
            "json" => ready_html("json", "application/json", pre_escaped(text)),
            "yaml" | "yml" => ready_html("json", "application/yaml", pre_escaped(text)),
            "csv" => ready_html("csv", "text/csv", render_csv(text)),
            _ => ready_html("txt", "text/plain", pre_escaped(text)),
        };
    }

    // 3) 未知二进制 → 仅下载
    dl("txt", "application/octet-stream")
}

fn image(bytes: &[u8], mime: &str) -> Ingested {
    // 预览产物 = 原图字节;sbx 以 <img> CSP 提供(SAN-2:img 渲染,脚本惰性)
    Ingested {
        normalized_type: "image".into(),
        mime: mime.into(),
        preview_status: "ready".into(),
        preview: Some(bytes.to_vec()),
        preview_content_type: mime.into(),
    }
}

fn ready_html(nt: &str, mime: &str, inner: String) -> Ingested {
    let html = format!(
        "<!doctype html><html><head><meta charset=\"utf-8\">\
         <style>body{{margin:0;padding:16px;font:13px/1.7 -apple-system,'PingFang SC',sans-serif;color:#20251f;background:#fff}}\
         pre{{white-space:pre-wrap;word-break:break-word;font-family:ui-monospace,Menlo,monospace;font-size:12px;margin:0}}\
         table{{border-collapse:collapse;font-size:12px}}th,td{{border:1px solid #e3e4de;padding:6px 10px;text-align:left}}\
         th{{background:#f5f6f1}}h1{{font-size:20px}}h2{{font-size:16px}}code{{background:#eef0ea;padding:1px 5px;border-radius:4px}}\
         blockquote{{border-left:3px solid #c9dcd7;margin:8px 0;padding:6px 12px;background:#eaf2f0;color:#4e7a72}}</style>\
         </head><body>{inner}</body></html>"
    );
    Ingested { normalized_type: nt.into(), mime: mime.into(), preview_status: "ready".into(), preview: Some(html.into_bytes()), preview_content_type: "text/html; charset=utf-8".into() }
}

fn dl(nt: &str, mime: &str) -> Ingested {
    Ingested { normalized_type: nt.into(), mime: mime.into(), preview_status: "download_only".into(), preview: None, preview_content_type: String::new() }
}

// ---- 安全渲染(转义为主,markdown 仅白名单结构)----
pub fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn pre_escaped(text: &str) -> String {
    format!("<pre>{}</pre>", html_escape(text))
}

fn render_csv(text: &str) -> String {
    let mut out = String::from("<table>");
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        out.push_str("<tr>");
        let tag = if i == 0 { "th" } else { "td" };
        for cell in line.split(',') {
            out.push_str(&format!("<{tag}>{}</{tag}>", html_escape(cell.trim())));
        }
        out.push_str("</tr>");
    }
    out.push_str("</table>");
    out
}

/// 极简 markdown:仅识别 #/##/>/```-less 段落 + **粗体** + `code`,全部转义,禁止原始 HTML。
fn render_md(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let e = html_escape(line);
        if let Some(h) = line.strip_prefix("## ") {
            out.push_str(&format!("<h2>{}</h2>", inline(&html_escape(h))));
        } else if let Some(h) = line.strip_prefix("# ") {
            out.push_str(&format!("<h1>{}</h1>", inline(&html_escape(h))));
        } else if let Some(q) = line.strip_prefix("> ") {
            out.push_str(&format!("<blockquote>{}</blockquote>", inline(&html_escape(q))));
        } else if line.trim().is_empty() {
            out.push_str("<div style=\"height:6px\"></div>");
        } else {
            out.push_str(&format!("<p>{}</p>", inline(&e)));
        }
    }
    out
}

fn inline(escaped: &str) -> String {
    // 在已转义文本上做 **bold** 与 `code`(不引入原始 HTML)
    let mut s = escaped.to_string();
    while let (Some(a), Some(b)) = (s.find("**"), s.rfind("**")) {
        if a == b {
            break;
        }
        let mid = &s[a + 2..b];
        if mid.contains("**") {
            break;
        }
        s = format!("{}<b>{}</b>{}", &s[..a], mid, &s[b + 2..]);
        break;
    }
    // `code`
    let mut result = String::new();
    let mut in_code = false;
    for ch in s.chars() {
        if ch == '`' {
            result.push_str(if in_code { "</code>" } else { "<code>" });
            in_code = !in_code;
        } else {
            result.push(ch);
        }
    }
    if in_code {
        result.push_str("</code>");
    }
    result
}
