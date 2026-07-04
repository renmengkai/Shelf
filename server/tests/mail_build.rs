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
