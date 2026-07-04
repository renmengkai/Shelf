//! 受控隔离转换(SDD §13:office→pdf via LibreOffice,video→封面 via ffmpeg)。
//! 在临时目录调用外部二进制,带超时;失败返回 None(调用方降级 download_only/unsupported)。

use std::process::Command;
use std::time::Duration;

fn bin_exists(name: &str) -> bool {
    Command::new(name).arg("--version").output().map(|o| o.status.success() || !o.stdout.is_empty()).unwrap_or(false)
}
pub fn have_soffice() -> bool {
    bin_exists("soffice")
}
pub fn have_ffmpeg() -> bool {
    bin_exists("ffmpeg")
}

fn tmpdir() -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("shelf-conv-{}-{}", std::process::id(), rand_tag()));
    let _ = std::fs::create_dir_all(&d);
    d
}
fn rand_tag() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    format!("{}", SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos())
}

/// 带超时运行:超时则 kill,返回是否成功。
fn run_timeout(mut cmd: Command, secs: u64) -> bool {
    match cmd.spawn() {
        Ok(mut child) => {
            let deadline = std::time::Instant::now() + Duration::from_secs(secs);
            loop {
                match child.try_wait() {
                    Ok(Some(status)) => return status.success(),
                    Ok(None) => {
                        if std::time::Instant::now() > deadline {
                            let _ = child.kill();
                            return false;
                        }
                        std::thread::sleep(Duration::from_millis(80));
                    }
                    Err(_) => return false,
                }
            }
        }
        Err(_) => false,
    }
}

/// office(docx/xlsx/pptx…)→ PDF 字节。禁网靠隔离环境;此处限时 30s。
pub fn office_to_pdf(bytes: &[u8], ext: &str) -> Option<Vec<u8>> {
    if !have_soffice() {
        return None;
    }
    let dir = tmpdir();
    let input = dir.join(format!("in.{ext}"));
    std::fs::write(&input, bytes).ok()?;
    // 持久共享 profile:LibreOffice 冷启动(~25s)只付一次,后续转换 ~2s
    let profile = std::env::temp_dir().join("shelf-lo-profile");
    let mut cmd = Command::new("soffice");
    cmd.arg("--headless")
        .arg("--norestore")
        .arg("--nolockcheck")
        .arg(format!("-env:UserInstallation=file://{}", profile.display()))
        .arg("--convert-to")
        .arg("pdf")
        .arg("--outdir")
        .arg(&dir)
        .arg(&input)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let ok = run_timeout(cmd, 90);
    let out = dir.join("in.pdf");
    let result = if ok && out.exists() { std::fs::read(&out).ok() } else { None };
    let _ = std::fs::remove_dir_all(&dir);
    result
}

/// video → 封面帧(JPEG)。限时 20s。
pub fn video_poster(bytes: &[u8], ext: &str) -> Option<Vec<u8>> {
    if !have_ffmpeg() {
        return None;
    }
    let dir = tmpdir();
    let input = dir.join(format!("in.{ext}"));
    std::fs::write(&input, bytes).ok()?;
    let out = dir.join("poster.jpg");
    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-y")
        .arg("-i")
        .arg(&input)
        .arg("-frames:v")
        .arg("1")
        .arg("-vf")
        .arg("scale=640:-1")
        .arg(&out)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let ok = run_timeout(cmd, 20);
    let result = if ok && out.exists() { std::fs::read(&out).ok() } else { None };
    let _ = std::fs::remove_dir_all(&dir);
    result
}
