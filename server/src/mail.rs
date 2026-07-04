//! 发信抽象 MailTransport(SDD §25.19 EMAIL-1)。
//! v1 实现:console(测试/本地捕获)+ resend(REST API)+ smtp + aliyun_directmail。

use crate::config::MailConfig;
use base64::Engine;

pub struct Email<'a> {
    pub to: &'a str,
    pub subject: &'a str,
    /// 设置密码 magic 链接 → Resend 模板变量 {{{magic_link}}}。
    pub magic_link: &'a str,
    /// 有效期文案(如 "15 分钟",由 magic_ttl_secs 推导)→ 模板变量 {{{expiry}}}。
    pub expiry: &'a str,
    /// 品牌名(cfg.app_name)→ 模板变量 {{{product_name}}} / 内联正文。
    pub product_name: &'a str,
}

/// 秒数转中文有效期文案(发信侧与 API 提示文案共用,保证口径一致)。
pub fn humanize_ttl(secs: i64) -> String {
    if secs > 0 && secs % 3600 == 0 {
        format!("{} 小时", secs / 3600)
    } else if secs > 0 && secs % 60 == 0 {
        format!("{} 分钟", secs / 60)
    } else {
        format!("{} 秒", secs)
    }
}

pub trait MailTransport: Send + Sync {
    fn send(&self, email: &Email) -> Result<(), String>;
    fn name(&self) -> &str;
}

/// 测试/本地捕获:magic 链接打印到终端。生产 serve 不允许 console。
pub struct ConsoleTransport;
impl MailTransport for ConsoleTransport {
    fn send(&self, email: &Email) -> Result<(), String> {
        println!(
            "\n─── [mail:console] magic 认证邮件 ───\n收件人: {}\n主题:   {}\n有效期: {}\n链接:   {}\n────────────────────────────────────\n",
            email.to, email.subject, email.expiry, email.magic_link
        );
        Ok(())
    }
    fn name(&self) -> &str {
        "console"
    }
}

/// 推荐默认:Resend REST API(EMAIL-1 resend)。
pub struct ResendTransport {
    pub api_key: String,
    pub from: String,     // "别名 <addr>" 或 "addr"
    pub template: String, // Resend 托管模板 id/别名;为空 → 回退内联 HTML(无需在 Resend 建模板)
}
impl ResendTransport {
    /// 构造 Resend /emails 请求体(纯函数,便于单测)。
    /// template 非空 → 走托管模板(变量 {{{magic_link}}} {{{expiry}}});
    /// template 为空 → 内联 HTML,把链接/有效期直接拼进正文,Resend 侧零配置。
    pub fn payload(&self, email: &Email) -> serde_json::Value {
        if self.template.is_empty() {
            serde_json::json!({
                "from": self.from,
                "to": [email.to],
                "subject": email.subject,
                "html": inline_html(email.magic_link, email.expiry, email.product_name),
            })
        } else {
            // 传了 template 就不能再带 html/text;缺的品牌变量在模板里配 fallback_value 兜底,避免 422。
            serde_json::json!({
                "from": self.from,
                "to": [email.to],
                "subject": email.subject,
                "template": {
                    "id": self.template,
                    "variables": { "magic_link": email.magic_link, "expiry": email.expiry, "product_name": email.product_name }
                },
            })
        }
    }
}
/// 内联 HTML 邮件正文(模板缺省回退用)。
pub fn inline_html(magic_link: &str, expiry: &str, product_name: &str) -> String {
    format!(
        "<div style=\"font-family:-apple-system,'PingFang SC',sans-serif;max-width:480px;margin:0 auto;color:#20251f\">\
         <h2 style=\"font-size:18px\">设置你的登录密码</h2>\
         <p>你被邀请加入 {product_name}。请在 <b>{expiry}</b> 内点击下方按钮设置登录密码:</p>\
         <p style=\"margin:22px 0\"><a href=\"{magic_link}\" style=\"background:#0e6e66;color:#fff;padding:11px 20px;border-radius:8px;text-decoration:none;font-weight:500\">设置密码并登录</a></p>\
         <p style=\"font-size:12px;color:#83887f\">或复制链接到浏览器打开:<br><a href=\"{magic_link}\">{magic_link}</a></p>\
         <p style=\"font-size:12px;color:#9aa096\">若非你本人操作,请忽略本邮件。</p></div>"
    )
}
impl MailTransport for ResendTransport {
    fn send(&self, email: &Email) -> Result<(), String> {
        let resp = ureq::post("https://api.resend.com/emails")
            .set("Authorization", &format!("Bearer {}", self.api_key))
            .set("Content-Type", "application/json")
            .send_json(self.payload(email));
        match resp {
            Ok(_) => Ok(()),
            Err(ureq::Error::Status(code, r)) => {
                let msg = r.into_string().unwrap_or_default();
                Err(format!("Resend 返回 {code}: {msg}"))
            }
            Err(e) => Err(format!("Resend 请求失败: {e}")),
        }
    }
    fn name(&self) -> &str {
        "resend"
    }
}

/// 通用 SMTP(EMAIL-8:TLS 必开)。163/QQ/Gmail 授权码 · Brevo/SMTP2GO。
pub struct SmtpTransport {
    pub host: String,
    pub port: u16,
    pub tls: String, // ssl | starttls
    pub username: String,
    pub password: String,
    pub from: String,
    pub insecure: bool, // 仅本地捕获测试:接受自签证书
}
impl MailTransport for SmtpTransport {
    fn send(&self, email: &Email) -> Result<(), String> {
        use lettre::transport::smtp::authentication::Credentials;
        use lettre::transport::smtp::client::{Tls, TlsParameters};
        use lettre::{Message, SmtpTransport as LSmtp, Transport};
        let msg = Message::builder()
            .from(self.from.parse().map_err(|e| format!("from 解析失败: {e}"))?)
            .to(email.to.parse().map_err(|e| format!("to 解析失败: {e}"))?)
            .subject(email.subject)
            .header(lettre::message::header::ContentType::TEXT_HTML)
            .body(format!("<p>请在 {exp} 内点击设置登录密码:</p><p><a href=\"{link}\">{link}</a></p>", exp = email.expiry, link = email.magic_link))
            .map_err(|e| format!("构造邮件失败: {e}"))?;
        let creds = Credentials::new(self.username.clone(), self.password.clone());
        let starttls = self.tls == "starttls";
        let mailer = if self.insecure {
            // 本地测试:自签证书 + 仍走 TLS 通道(EMAIL-8:不裸传凭据)
            let tls = TlsParameters::builder(self.host.clone())
                .dangerous_accept_invalid_certs(true)
                .dangerous_accept_invalid_hostnames(true)
                .build()
                .map_err(|e| e.to_string())?;
            let tls = if starttls { Tls::Required(tls) } else { Tls::Wrapper(tls) };
            LSmtp::builder_dangerous(&self.host).port(self.port).tls(tls).credentials(creds).build()
        } else {
            let builder = if starttls {
                LSmtp::starttls_relay(&self.host).map_err(|e| e.to_string())?
            } else {
                LSmtp::relay(&self.host).map_err(|e| e.to_string())?
            };
            builder.port(self.port).credentials(creds).build()
        };
        mailer.send(&msg).map(|_| ()).map_err(|e| format!("SMTP 发送失败: {e}"))
    }
    fn name(&self) -> &str {
        "smtp"
    }
}

/// 阿里云邮件推送 DirectMail(SingleSendMail,POP 签名)。
pub struct DirectMailTransport {
    pub region: String,
    pub key_id: String,
    pub key_secret: String,
    pub from_address: String,
    pub from_alias: String,
}
impl MailTransport for DirectMailTransport {
    fn send(&self, email: &Email) -> Result<(), String> {
        use hmac::{Hmac, Mac};
        use sha1::Sha1;
        let ts = iso8601_utc();
        let nonce = format!("{}{}", ts, rand_hex());
        let html = format!("<p>请在 {exp} 内点击设置登录密码:</p><p><a href=\"{l}\">{l}</a></p>", exp = email.expiry, l = email.magic_link);
        // 公共 + 业务参数
        let mut params: Vec<(String, String)> = vec![
            ("Action".into(), "SingleSendMail".into()),
            ("AccessKeyId".into(), self.key_id.clone()),
            ("Format".into(), "JSON".into()),
            ("RegionId".into(), self.region.clone()),
            ("SignatureMethod".into(), "HMAC-SHA1".into()),
            ("SignatureNonce".into(), nonce),
            ("SignatureVersion".into(), "1.0".into()),
            ("Timestamp".into(), ts),
            ("Version".into(), "2015-11-23".into()),
            ("AccountName".into(), self.from_address.clone()),
            ("AddressType".into(), "1".into()),
            ("ReplyToAddress".into(), "false".into()),
            ("ToAddress".into(), email.to.into()),
            ("Subject".into(), email.subject.into()),
            ("HtmlBody".into(), html),
            ("FromAlias".into(), self.from_alias.clone()),
        ];
        params.sort_by(|a, b| a.0.cmp(&b.0));
        let canonical = params.iter().map(|(k, v)| format!("{}={}", pop_encode(k), pop_encode(v))).collect::<Vec<_>>().join("&");
        let string_to_sign = format!("POST&{}&{}", pop_encode("/"), pop_encode(&canonical));
        let mut mac = Hmac::<Sha1>::new_from_slice(format!("{}&", self.key_secret).as_bytes()).unwrap();
        mac.update(string_to_sign.as_bytes());
        let sig = base64::engine::general_purpose::STANDARD.encode(mac.finalize().into_bytes());
        params.push(("Signature".into(), sig));

        let endpoint = format!("https://dm.{}.aliyuncs.com/", self.region);
        let form: Vec<(&str, &str)> = params.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        match ureq::post(&endpoint).send_form(&form) {
            Ok(_) => Ok(()),
            Err(ureq::Error::Status(code, r)) => Err(format!("DirectMail 返回 {code}: {}", r.into_string().unwrap_or_default())),
            Err(e) => Err(format!("DirectMail 请求失败: {e}")),
        }
    }
    fn name(&self) -> &str {
        "aliyun_directmail"
    }
}

fn iso8601_utc() -> String {
    // 无 chrono:手算 UTC(足够 DirectMail 用)
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
    let days = secs / 86400;
    let rem = secs % 86400;
    let (h, mi, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}
// Howard Hinnant civil_from_days
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}
fn rand_hex() -> String {
    use rand::RngCore;
    let mut b = [0u8; 6];
    rand::thread_rng().fill_bytes(&mut b);
    hex::encode(b)
}
/// 阿里云 POP 百分号编码。
fn pop_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        let c = *b;
        if c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.' | b'~') {
            out.push(c as char);
        } else {
            out.push_str(&format!("%{c:02X}"));
        }
    }
    out
}

/// 按配置构造发信实现(四种全部真实可用;凭据缺失时报错)。
pub fn build(cfg: &MailConfig) -> Result<Box<dyn MailTransport>, String> {
    match cfg.transport.as_str() {
        "console" => Ok(Box::new(ConsoleTransport)),
        "resend" => {
            let key = cfg.resend_api_key.clone().ok_or("缺 RESEND_API_KEY")?;
            let from = if cfg.from_alias.is_empty() {
                cfg.from_address.clone()
            } else {
                format!("{} <{}>", cfg.from_alias, cfg.from_address)
            };
            Ok(Box::new(ResendTransport { api_key: key, from, template: cfg.resend_template.clone() }))
        }
        "smtp" => Ok(Box::new(SmtpTransport {
            host: cfg.smtp_host.clone().ok_or("缺 [mail].host")?,
            port: cfg.smtp_port.unwrap_or(465),
            tls: cfg.smtp_tls.clone().unwrap_or_else(|| "ssl".into()),
            username: cfg.smtp_username.clone().ok_or("缺 [mail].username")?,
            password: cfg.smtp_password.clone().ok_or("缺 SHELF_SMTP_PASSWORD")?,
            from: if cfg.from_alias.is_empty() { cfg.from_address.clone() } else { format!("{} <{}>", cfg.from_alias, cfg.from_address) },
            insecure: cfg.smtp_insecure,
        })),
        "aliyun_directmail" => Ok(Box::new(DirectMailTransport {
            region: cfg.dm_region.clone().unwrap_or_else(|| "cn-hangzhou".into()),
            key_id: cfg.dm_key_id.clone().ok_or("缺 ALIYUN_DM_ACCESS_KEY_ID")?,
            key_secret: cfg.dm_key_secret.clone().ok_or("缺 ALIYUN_DM_ACCESS_KEY_SECRET")?,
            from_address: cfg.from_address.clone(),
            from_alias: cfg.from_alias.clone(),
        })),
        other => Err(format!("未知 transport: {other}")),
    }
}
