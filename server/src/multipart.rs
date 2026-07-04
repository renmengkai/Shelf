//! 极简 multipart/form-data 解析(仅够上传:字段 + 单文件)。SDD §15 M-4 允许 multipart mutation。

pub struct Part {
    pub name: String,
    pub filename: Option<String>,
    pub data: Vec<u8>,
}

/// 从 Content-Type 提取 boundary。
pub fn boundary(content_type: &str) -> Option<String> {
    content_type.split(';').find_map(|kv| {
        let kv = kv.trim();
        kv.strip_prefix("boundary=").map(|b| b.trim_matches('"').to_string())
    })
}

pub fn parse(boundary: &str, body: &[u8]) -> Vec<Part> {
    let delim = format!("--{boundary}").into_bytes();
    let mut parts = vec![];
    for seg in split(body, &delim) {
        // 去掉段首尾的 \r\n;跳过空段与结束标记 "--"
        let seg = trim_crlf(seg);
        if seg.is_empty() || seg == b"--" {
            continue;
        }
        // headers \r\n\r\n body
        if let Some(pos) = find(seg, b"\r\n\r\n") {
            let (head, rest) = seg.split_at(pos);
            let data = trim_crlf(&rest[4..]).to_vec();
            let head = String::from_utf8_lossy(head);
            let (mut name, mut filename) = (String::new(), None);
            for line in head.split("\r\n") {
                if let Some(cd) = line.strip_prefix("Content-Disposition:") {
                    for kv in cd.split(';') {
                        let kv = kv.trim();
                        if let Some(v) = kv.strip_prefix("name=") {
                            name = v.trim_matches('"').to_string();
                        } else if let Some(v) = kv.strip_prefix("filename=") {
                            filename = Some(v.trim_matches('"').to_string());
                        }
                    }
                }
            }
            parts.push(Part { name, filename, data });
        }
    }
    parts
}

fn split<'a>(data: &'a [u8], delim: &[u8]) -> Vec<&'a [u8]> {
    let mut out = vec![];
    let mut start = 0;
    let mut i = 0;
    while i + delim.len() <= data.len() {
        if &data[i..i + delim.len()] == delim {
            out.push(&data[start..i]);
            i += delim.len();
            start = i;
        } else {
            i += 1;
        }
    }
    out.push(&data[start..]);
    out
}
fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}
fn trim_crlf(mut s: &[u8]) -> &[u8] {
    while s.first() == Some(&b'\r') || s.first() == Some(&b'\n') {
        s = &s[1..];
    }
    while s.last() == Some(&b'\r') || s.last() == Some(&b'\n') {
        s = &s[..s.len() - 1];
    }
    s
}
