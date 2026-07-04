//! Shelf · 后端(SDD v1.3)。
//! 已实现:鉴权全流(邮箱+密码+magic-link)· 发信四 transport(console/resend/smtp/aliyun_directmail)·
//! 目录/版本/软删联动 · 摄入转换(office→PDF / video 封面 / pdf 直渲)· signed 预览网关 + sbx 断网 CSP ·
//! public 直链 · §9 授权矩阵 + Origin/CSRF · multipart · import · 审计 hash chain · doctor · cloudflared 隧道 ·
//! 前端 SPA 嵌入(assets,单文件发行:一个可执行文件即托管 API + 前端)。

pub mod api;
pub mod assets;
pub mod audit;
pub mod auth;
pub mod catalog;
pub mod config;
pub mod content_store;
pub mod convert;
pub mod db;
pub mod doctor;
pub mod import;
pub mod ingest;
pub mod mail;
pub mod multipart;
pub mod signed;
pub mod tunnel;
