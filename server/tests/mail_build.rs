//! 发信 transport 构造测试(四种均真实可构造;缺凭据报错)。不真发(需外部服务)。

use shelf_server::config::Config;
use shelf_server::mail::{self, Email, ResendTransport};

fn cfg(toml: &str, env: &[(&str, &str)]) -> Config {
    let env = env.to_vec();
    Config::from_parts(toml, |k| env.iter().find(|(kk, _)| *kk == k).map(|(_, v)| v.to_string())).unwrap()
}

#[test]
fn all_four_transports_build() {
    let console = cfg("[mail]\ntransport='console'\n", &[]);
    assert_eq!(mail::build(&console.mail).unwrap().name(), "console");

    let resend = cfg("[mail]\ntransport='resend'\nfrom_address='no-reply@x.com'\n", &[("RESEND_API_KEY", "re_test")]);
    assert_eq!(mail::build(&resend.mail).unwrap().name(), "resend");

    let smtp = cfg("[mail]\ntransport='smtp'\nhost='smtp.163.com'\nport=465\ntls='ssl'\nusername='u@163.com'\nfrom_address='u@163.com'\n", &[("SHELF_SMTP_PASSWORD", "authcode")]);
    assert_eq!(mail::build(&smtp.mail).unwrap().name(), "smtp");

    let dm = cfg("[mail]\ntransport='aliyun_directmail'\nfrom_address='no-reply@x.com'\n", &[("ALIYUN_DM_ACCESS_KEY_ID", "id"), ("ALIYUN_DM_ACCESS_KEY_SECRET", "sec")]);
    assert_eq!(mail::build(&dm.mail).unwrap().name(), "aliyun_directmail");
}

#[test]
fn resend_payload_inline_fallback_vs_hosted_template() {
    let email = Email { to: "a@x.com", subject: "设置密码", magic_link: "https://app/set-password?token=TOK", expiry: "15 分钟", product_name: "示例查阅" };

    // 模板为空 → 内联 HTML(无 template 字段,html 含链接与有效期)
    let inline = ResendTransport { api_key: "k".into(), from: "vault@mengkai.ren".into(), template: String::new() };
    let p = inline.payload(&email);
    assert!(p.get("template").is_none(), "空模板不应带 template");
    let html = p["html"].as_str().unwrap();
    assert!(html.contains("token=TOK"), "内联正文应含 magic 链接");
    assert!(html.contains("15 分钟"), "内联正文应含有效期");
    assert!(html.contains("示例查阅"), "内联正文应含品牌名");

    // 模板非空 → 走托管模板(无 html,template.id + variables)
    let hosted = ResendTransport { api_key: "k".into(), from: "vault@mengkai.ren".into(), template: "vault".into() };
    let p2 = hosted.payload(&email);
    assert!(p2.get("html").is_none(), "托管模板不应带 html");
    assert_eq!(p2["template"]["id"], "vault");
    assert_eq!(p2["template"]["variables"]["magic_link"], "https://app/set-password?token=TOK");
    assert_eq!(p2["template"]["variables"]["expiry"], "15 分钟");
    assert_eq!(p2["template"]["variables"]["product_name"], "示例查阅");
}

#[test]
fn missing_credentials_error() {
    let smtp = cfg("[mail]\ntransport='smtp'\nhost='smtp.163.com'\nusername='u@163.com'\n", &[]);
    assert!(mail::build(&smtp.mail).is_err()); // 缺 SHELF_SMTP_PASSWORD

    let resend = cfg("[mail]\ntransport='resend'\nfrom_address='x@x.com'\n", &[]);
    assert!(mail::build(&resend.mail).is_err()); // 缺 RESEND_API_KEY
}

#[test]
fn production_validate_rejects_insecure_defaults() {
    let missing_key = cfg("[mail]\ntransport='resend'\nfrom_address='x@x.com'\n", &[("RESEND_API_KEY", "re_test")]);
    assert!(missing_key.validate().is_err());

    let console = cfg("[mail]\ntransport='console'\n", &[("SHELF_SIGNING_KEY", "0123456789abcdef0123456789abcdef")]);
    assert!(console.validate().is_err());

    let prod = cfg(
        "[mail]\ntransport='resend'\nfrom_address='x@x.com'\n",
        &[("RESEND_API_KEY", "re_test"), ("SHELF_SIGNING_KEY", "0123456789abcdef0123456789abcdef")],
    );
    assert!(prod.validate().is_ok());
}

#[test]
fn env_overrides_runtime_config_fields() {
    let cfg = cfg(
        "[app]\norigin='http://toml.local'\n[lan]\nport=7000\n[mail]\ntransport='resend'\nfrom_address='toml@x.com'\n",
        &[
            ("SHELF_APP_ORIGIN", "http://env.local:9090"),
            ("SHELF_PORT", "9090"),
            ("SHELF_MAIL_TRANSPORT", "smtp"),
            ("SHELF_MAIL_FROM_ADDRESS", "env@x.com"),
            ("SHELF_SMTP_HOST", "smtp.example.com"),
            ("SHELF_SMTP_PORT", "587"),
            ("SHELF_SMTP_TLS", "starttls"),
            ("SHELF_SMTP_USERNAME", "env@x.com"),
            ("SHELF_SMTP_PASSWORD", "secret"),
            ("SHELF_SIGNING_KEY", "0123456789abcdef0123456789abcdef"),
        ],
    );

    assert_eq!(cfg.app_origin, "http://env.local:9090");
    assert_eq!(cfg.port, 9090);
    assert_eq!(cfg.mail.transport, "smtp");
    assert_eq!(cfg.mail.from_address, "env@x.com");
    assert_eq!(cfg.mail.smtp_host.as_deref(), Some("smtp.example.com"));
    assert_eq!(cfg.mail.smtp_port, Some(587));
    assert_eq!(cfg.mail.smtp_tls.as_deref(), Some("starttls"));
    assert_eq!(cfg.mail.smtp_username.as_deref(), Some("env@x.com"));
    assert!(cfg.validate().is_ok());
}
