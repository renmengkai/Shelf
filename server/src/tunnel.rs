//! cloudflared 隧道(SDD §19)。命名隧道走 API token(CF_API_TOKEN);
//! quick 隧道(trycloudflare)零账号,dev 用。真正建连需 cloudflared 二进制 + 出网(+ 命名隧道需 CF 账号)。

use std::process::{Child, Command, Stdio};

pub fn have_cloudflared() -> bool {
    Command::new("cloudflared").arg("--version").output().map(|o| o.status.success()).unwrap_or(false)
}

pub fn version() -> Option<String> {
    let o = Command::new("cloudflared").arg("--version").output().ok()?;
    Some(String::from_utf8_lossy(&o.stdout).trim().to_string())
}

/// quick 隧道参数(零账号,暴露 app origin)。
pub fn quick_args(app_port: u16) -> Vec<String> {
    vec!["tunnel".into(), "--url".into(), format!("http://127.0.0.1:{app_port}"), "--no-autoupdate".into()]
}

/// 命名隧道 run 参数(生产:需已 `cloudflared tunnel create` + CF_API_TOKEN + config)。
pub fn named_run_args(tunnel_name: &str, config_path: &str) -> Vec<String> {
    vec!["tunnel".into(), "--config".into(), config_path.into(), "--no-autoupdate".into(), "run".into(), tunnel_name.into()]
}

/// 生成 cloudflared ingress 配置(app + sbx 双 host → 本地双端口)。
pub fn ingress_config(hostname: &str, sandbox_host: &str, app_port: u16, sbx_port: u16, tunnel_uuid: &str) -> String {
    format!(
        "tunnel: {tunnel_uuid}\ncredentials-file: ~/.cloudflared/{tunnel_uuid}.json\ningress:\n  - hostname: {hostname}\n    service: http://127.0.0.1:{app_port}\n  - hostname: {sandbox_host}\n    service: http://127.0.0.1:{sbx_port}\n  - service: http_status:404\n"
    )
}

/// 启动 quick 隧道进程(dev)。返回子进程句柄;公开 URL 打印到其 stderr。
/// 传一个空 --config,避免继承用户 ~/.cloudflared/config.yml(否则 --url 会被其 ingress 覆盖)。
pub fn spawn_quick(app_port: u16) -> Result<Child, String> {
    if !have_cloudflared() {
        return Err("未找到 cloudflared(先 shelf install-deps)".into());
    }
    let empty_cfg = std::env::temp_dir().join("shelf-cf-empty.yml");
    let _ = std::fs::write(&empty_cfg, "");
    let mut args = quick_args(app_port);
    args.push("--config".into());
    args.push(empty_cfg.to_string_lossy().to_string());
    Command::new("cloudflared")
        .args(args)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| format!("启动 cloudflared 失败: {e}"))
}

/// 反向清理:终止 cloudflared 进程 + 删本地隧道配置(不删数据)。
pub fn down(purge_data: bool, shelf_dir: &std::path::Path) -> Result<(), String> {
    let _ = Command::new("pkill").arg("-f").arg("cloudflared").output();
    let tdir = shelf_dir.join("tunnel");
    if tdir.exists() {
        let _ = std::fs::remove_dir_all(&tdir);
    }
    if purge_data {
        // --purge:连数据一并删(高危,CLI 层已要求 confirm)
        for sub in ["blobs", "previews", "state.sqlite", "audit.jsonl"] {
            let p = shelf_dir.join(sub);
            let _ = if p.is_dir() { std::fs::remove_dir_all(&p) } else { std::fs::remove_file(&p) };
        }
    }
    Ok(())
}
