//! 配置加载:shelf.toml(非机密)+ 环境变量(机密)。
//! 机密(RESEND_API_KEY / SHELF_SIGNING_KEY / SHELF_SMTP_PASSWORD / ALIYUN_DM_*)绝不进 toml。

use serde::Deserialize;

/// 品牌名缺省值(shelf.toml [app].name 可覆盖)—— 全后端唯一写死处。
pub const DEFAULT_APP_NAME: &str = "AutoForge · Shelf";

#[derive(Debug, Clone)]
pub struct Config {
    /// 品牌名([app].name):邮件主题等文案用,不再散落写死。
    pub app_name: String,
    pub app_origin: String,
    pub bind: String,
    pub port: u16,
    pub signing_key: String,
    pub sbx_key: String,
    pub magic_ttl_secs: i64,
    pub session_ttl_secs: i64,
    pub mail: MailConfig,
    pub db_path: String,
    pub open: bool,
    pub download_reviewer: bool,
    pub download_admin: bool,
    pub download_public: bool,
}

impl Config {
    /// sbx 端口 = app 端口 + 1(物理双 origin)。
    pub fn sbx_port(&self) -> u16 {
        self.port + 1
    }
    fn url_host(&self) -> String {
        if self.bind == "0.0.0.0" { "127.0.0.1".to_string() } else { self.bind.clone() }
    }
    pub fn api_origin(&self) -> String {
        format!("http://{}:{}", self.url_host(), self.port)
    }
    pub fn sbx_origin(&self) -> String {
        format!("http://{}:{}", self.url_host(), self.sbx_port())
    }
}

#[derive(Debug, Clone)]
pub struct MailConfig {
    /// resend | aliyun_directmail | smtp | console
    pub transport: String,
    pub from_address: String,
    pub from_alias: String,
    // resend
    pub resend_api_key: Option<String>,
    /// Resend 托管模板 id/别名(来自 shelf.toml [mail].template;在 Resend 控制台维护)。
    /// 缺省为空 → 走内联 HTML(不依赖托管模板);填了才切到 Resend 托管模板。
    pub resend_template: String,
    // smtp
    pub smtp_host: Option<String>,
    pub smtp_port: Option<u16>,
    pub smtp_tls: Option<String>,
    pub smtp_username: Option<String>,
    pub smtp_password: Option<String>,
    /// 仅本地/dev:接受自签 TLS 证书(生产禁用,EMAIL-8 仍要求 TLS 通道)。
    pub smtp_insecure: bool,
    // aliyun directmail
    pub dm_region: Option<String>,
    pub dm_key_id: Option<String>,
    pub dm_key_secret: Option<String>,
}

// ---- shelf.toml 反序列化结构(仅非机密字段) ----
#[derive(Debug, Default, Deserialize)]
struct TomlRoot {
    auth: Option<TomlAuth>,
    mail: Option<TomlMail>,
    app: Option<TomlApp>,
    lan: Option<TomlLan>,
    download: Option<TomlDownload>,
}
#[derive(Debug, Default, Deserialize)]
struct TomlDownload {
    reviewer_default: Option<bool>,
    admin_default: Option<bool>,
    public_default: Option<bool>,
}
#[derive(Debug, Default, Deserialize)]
struct TomlAuth {
    session_duration: Option<String>,
    magic_ttl: Option<String>,
}
#[derive(Debug, Default, Deserialize)]
struct TomlMail {
    transport: Option<String>,
    from_address: Option<String>,
    from_alias: Option<String>,
    template: Option<String>,
    host: Option<String>,
    port: Option<u16>,
    tls: Option<String>,
    username: Option<String>,
    insecure: Option<bool>,
}
#[derive(Debug, Default, Deserialize)]
struct TomlApp {
    name: Option<String>,
    origin: Option<String>,
    db_path: Option<String>,
}
#[derive(Debug, Default, Deserialize)]
struct TomlLan {
    bind: Option<String>,
    port: Option<u16>,
    open: Option<bool>,
}

fn parse_duration_secs(s: &str, default: i64) -> i64 {
    let s = s.trim();
    let (num, mult) = if let Some(v) = s.strip_suffix('h') {
        (v, 3600)
    } else if let Some(v) = s.strip_suffix('m') {
        (v, 60)
    } else if let Some(v) = s.strip_suffix('s') {
        (v, 1)
    } else {
        (s, 1)
    };
    num.trim().parse::<i64>().map(|n| n * mult).unwrap_or(default)
}

impl Config {
    /// 从 toml 文本 + 环境闭包加载(闭包便于测试注入)。
    pub fn from_parts(toml_text: &str, env: impl Fn(&str) -> Option<String>) -> Result<Config, String> {
        let root: TomlRoot = toml::from_str(toml_text).map_err(|e| format!("shelf.toml 解析失败: {e}"))?;
        let m = root.mail.unwrap_or_default();
        let a = root.auth.unwrap_or_default();
        let app = root.app.unwrap_or_default();
        let lan = root.lan.unwrap_or_default();

        let app_name = app.name.clone().unwrap_or_else(|| DEFAULT_APP_NAME.into());

        let transport = m.transport.unwrap_or_else(|| "console".into());
        let mail = MailConfig {
            transport: transport.clone(),
            from_address: m.from_address.unwrap_or_else(|| "no-reply@example.com".into()),
            from_alias: m.from_alias.unwrap_or_else(|| app_name.clone()),
            resend_api_key: env("RESEND_API_KEY"),
            resend_template: m.template.unwrap_or_default(), // 缺省为空 → ResendTransport 回退内联 HTML
            smtp_host: m.host,
            smtp_port: m.port,
            smtp_tls: m.tls,
            smtp_username: m.username,
            smtp_password: env("SHELF_SMTP_PASSWORD"),
            smtp_insecure: m.insecure.unwrap_or(false),
            dm_region: env("ALIYUN_DM_REGION").or_else(|| Some("cn-hangzhou".into())),
            dm_key_id: env("ALIYUN_DM_ACCESS_KEY_ID"),
            dm_key_secret: env("ALIYUN_DM_ACCESS_KEY_SECRET"),
        };

        let signing_key = env("SHELF_SIGNING_KEY").unwrap_or_else(|| {
            // 开发兜底:固定 dev key(生产必须显式设置,见 doctor)
            "dev-insecure-signing-key-change-me".into()
        });
        let sbx_key = env("SHELF_SBX_KEY").unwrap_or_else(|| format!("{signing_key}:sbx"));
        let dl = root.download.unwrap_or_default();

        Ok(Config {
            app_name,
            // 缺省 = 单文件形态:前端由本二进制在 app 端口(8080)同源托管,零配置即可用。
            // dev(Vite :5173)/ LAN / tunnel 形态须在 shelf.toml [app].origin 显式覆盖。
            app_origin: app.origin.unwrap_or_else(|| "http://localhost:8080".into()),
            bind: lan.bind.unwrap_or_else(|| "127.0.0.1".into()),
            port: lan.port.unwrap_or(8080),
            signing_key,
            sbx_key,
            magic_ttl_secs: a.magic_ttl.as_deref().map(|s| parse_duration_secs(s, 900)).unwrap_or(900),
            session_ttl_secs: a.session_duration.as_deref().map(|s| parse_duration_secs(s, 28800)).unwrap_or(28800),
            mail,
            db_path: app.db_path.unwrap_or_else(|| ".shelf/state.sqlite".into()),
            open: lan.open.unwrap_or(false),
            download_reviewer: dl.reviewer_default.unwrap_or(false),
            download_admin: dl.admin_default.unwrap_or(true),
            download_public: dl.public_default.unwrap_or(false),
        })
    }

    /// 校验发信凭据齐备(对应 SDD §25.1 AUTH-2 / §25.19 EMAIL-4)。
    pub fn validate(&self) -> Result<(), String> {
        match self.mail.transport.as_str() {
            "console" => Ok(()),
            "resend" => {
                if self.mail.resend_api_key.as_deref().unwrap_or("").is_empty() {
                    return Err("transport=resend 需环境变量 RESEND_API_KEY(re_xxx)".into());
                }
                if self.mail.from_address.is_empty() {
                    return Err("transport=resend 需 [mail].from_address(Resend 已验证域名下地址)".into());
                }
                Ok(())
            }
            "smtp" => {
                if self.mail.smtp_host.is_none() || self.mail.smtp_username.is_none() {
                    return Err("transport=smtp 需 host/port/tls/username + env SHELF_SMTP_PASSWORD".into());
                }
                if self.mail.smtp_password.as_deref().unwrap_or("").is_empty() {
                    return Err("transport=smtp 需环境变量 SHELF_SMTP_PASSWORD".into());
                }
                Ok(())
            }
            "aliyun_directmail" => {
                if self.mail.dm_key_id.is_none() || self.mail.dm_key_secret.is_none() {
                    return Err("transport=aliyun_directmail 需 env ALIYUN_DM_ACCESS_KEY_ID/_SECRET".into());
                }
                Ok(())
            }
            other => Err(format!("未知 transport: {other}(应为 resend|aliyun_directmail|smtp|console)")),
        }
    }
}
