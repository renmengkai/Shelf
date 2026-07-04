import { useStore, passwordOk, emailOk } from "../../store/store";
import { APP_NAME } from "../../brand";
import { color, radius, shadow } from "../../theme/tokens";
import { ErrorCircle } from "../../components/icons";

export function LoginScreen() {
  const { s } = useStore();
  const mobile = s.viewport === "mobile";
  const card = <LoginCard />;
  return (
    <div
      data-screen={mobile ? "移动-登录页" : "桌面-登录页"}
      style={{ flex: 1, minHeight: "calc(100vh - 42px)", display: "flex", alignItems: "center", justifyContent: "center", background: color.pageBg, padding: 20 }}
    >
      {mobile ? (
        <div style={{ width: 380, maxWidth: "100%", height: 720, background: color.appBg, borderRadius: 30, border: "9px solid #16201D", overflow: "hidden", display: "flex", alignItems: "center", justifyContent: "center", boxShadow: shadow.modal, padding: 20 }}>
          {card}
        </div>
      ) : (
        card
      )}
    </div>
  );
}

function LoginCard() {
  const { s } = useStore();
  const v = s.loginVariant;
  return (
    <div style={{ width: 360, maxWidth: "100%", background: color.panel, borderRadius: radius.xl, boxShadow: shadow.menu, padding: "32px 30px", display: "flex", flexDirection: "column", alignItems: "center", gap: 4 }}>
      <div style={{ width: 40, height: 40, borderRadius: 10, background: color.brand, color: "#fff", display: "flex", alignItems: "center", justifyContent: "center", fontSize: 18, fontWeight: 700, marginBottom: 6 }}>评</div>
      <div style={{ fontSize: 17, fontWeight: 650 }}>{APP_NAME}</div>
      <div style={{ fontSize: 12, color: color.muted, marginBottom: 14 }}>机密交付物 · 指定查阅人登录</div>

      {v === "login" && <LoginForm />}
      {v === "register" && <RegisterForm />}
      {v === "sent" && <SentPane />}
      {v === "setpw" && <SetPwForm />}
      {v === "open" && <OpenPane />}
      {v === "invalid" && <ErrorPane title="邀请已失效" desc="该邀请链接已被使用或已过期,请向管理员索取新的邀请。" />}
      {v === "unauth" && <ErrorPane title="未授权访问" desc="该邮箱不在本项目查阅名单中,请联系管理员签发邀请。" />}
    </div>
  );
}

// ── 回访:邮箱 + 密码 ──
function LoginForm() {
  const { s, d } = useStore();
  const ok = emailOk(s) && s.authPw1.length > 0 && !s.authBusy;
  return (
    <>
      <Field label="邮箱" type="email" value={s.authEmail} onChange={(v) => d({ t: "authInput", field: "email", v })} placeholder="you@example.com" autoFocus />
      <Field label="密码" type="password" value={s.authPw1} onChange={(v) => d({ t: "authInput", field: "pw1", v })} placeholder="登录密码" />
      <AuthError />
      <PrimaryBtn label={s.authBusy ? "登录中…" : "登录"} disabled={!ok} onClick={() => d({ t: "authLogin" })} />
      <div style={{ marginTop: 10, fontSize: 11.5, color: color.muted, textAlign: "center", lineHeight: 1.7 }}>
        首次使用?请打开管理员发给你的<b style={{ color: color.brandText, cursor: "pointer" }} onClick={() => d({ t: "loginVariant", v: "register" })}>邀请链接</b>注册
      </div>
    </>
  );
}

function AuthError() {
  const { s } = useStore();
  if (!s.authError) return null;
  return (
    <div style={{ width: "100%", marginTop: 8, fontSize: 11.5, color: color.danger, textAlign: "center" }}>
      {s.authError}
    </div>
  );
}

// ── 邀请落地:输入邮箱 → 发认证邮件 ──
function RegisterForm() {
  const { s, d } = useStore();
  const missingInvite = s.live && !s.inviteToken;
  return (
    <>
      {missingInvite ? (
        <div style={{ width: "100%", marginBottom: 8, padding: "10px 12px", borderRadius: radius.md, background: color.warnBg, border: `1px solid ${color.warnBorder}`, fontSize: 11.5, color: color.warnText, lineHeight: 1.6 }}>
          未检测到有效邀请。请通过管理员发给你的完整邀请链接进入本页。
        </div>
      ) : (
        <div style={{ width: "100%", marginBottom: 8, padding: "10px 12px", borderRadius: radius.md, background: color.brandTint, border: `1px solid ${color.brandBorder}`, fontSize: 11.5, color: color.brandMeta, lineHeight: 1.6 }}>
          已通过邀请链接进入。输入邮箱,我们将发送一封含认证链接的邮件用于设置登录密码。
        </div>
      )}
      <Field label="邮箱" type="email" value={s.authEmail} onChange={(v) => d({ t: "authInput", field: "email", v })} placeholder="you@example.com" autoFocus />
      <AuthError />
      <PrimaryBtn label={s.authBusy ? "发送中…" : "发送认证邮件"} disabled={!emailOk(s) || s.authBusy || missingInvite} onClick={() => d({ t: "authRegister" })} />
    </>
  );
}

// ── 邮件已发 ──
function SentPane() {
  const { s, d } = useStore();
  return (
    <>
      <div style={{ marginTop: 4, width: 44, height: 44, borderRadius: "50%", background: color.brandTint, display: "flex", alignItems: "center", justifyContent: "center" }}>
        <svg width="22" height="22" viewBox="0 0 24 24" fill="none"><rect x="3" y="5" width="18" height="14" rx="2.5" stroke={color.brand} strokeWidth="1.5" /><path d="M4 6.5L12 12.5L20 6.5" stroke={color.brand} strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" /></svg>
      </div>
      <div style={{ marginTop: 8, fontSize: 13.5, fontWeight: 600 }}>认证邮件已发送</div>
      <div style={{ fontSize: 12, color: color.muted2, textAlign: "center", lineHeight: 1.7 }}>
        已向 <b style={{ color: color.ink3 }}>{s.authEmail || "you@example.com"}</b> 发送认证链接<br />请在 15 分钟内打开邮件中的链接设置密码
      </div>
      {!s.live && (
        <button onClick={() => d({ t: "loginVariant", v: "setpw" })} className="brand-btn hoverable" style={{ ...primaryStyle, marginTop: 14 }}>
          打开邮件中的链接(演示)
        </button>
      )}
      {s.live && s.devMagicLink && (
        <a href={s.devMagicLink} className="brand-btn hoverable" style={{ ...primaryStyle, marginTop: 14, display: "flex", alignItems: "center", justifyContent: "center", textDecoration: "none" }}>
          打开认证链接(开发环境)
        </a>
      )}
    </>
  );
}

// ── magic 链接:设置两次密码 ──
function SetPwForm() {
  const { s, d } = useStore();
  const ok = passwordOk(s);
  const mismatch = s.authPw2.length > 0 && s.authPw1 !== s.authPw2;
  return (
    <>
      <div style={{ width: "100%", marginBottom: 6, fontSize: 12, color: color.muted, textAlign: "center" }}>
        为 <b style={{ color: color.ink3 }}>{s.authEmail || (s.live ? "你的账号" : "you@example.com")}</b> 设置登录密码
      </div>
      <Field label="设置密码" type="password" value={s.authPw1} onChange={(v) => d({ t: "authInput", field: "pw1", v })} placeholder="至少 10 位" autoFocus />
      <Field label="再次输入" type="password" value={s.authPw2} onChange={(v) => d({ t: "authInput", field: "pw2", v })} placeholder="重复密码" />
      <div style={{ width: "100%", minHeight: 16, fontSize: 11, color: mismatch ? color.danger : color.muted2, marginTop: -2 }}>
        {mismatch ? "两次输入不一致" : s.authPw1.length > 0 && s.authPw1.length < 10 ? "密码至少 10 位" : "两次一致且不少于 10 位即可提交"}
      </div>
      <AuthError />
      <PrimaryBtn label={s.authBusy ? "提交中…" : "完成注册并登录"} disabled={!ok || s.authBusy} onClick={() => d({ t: "authSetPw" })} />
    </>
  );
}

function OpenPane() {
  const { d } = useStore();
  return (
    <>
      <div style={{ marginTop: 2, width: "100%", padding: "16px 14px", borderRadius: radius.lg, background: color.warnBg, border: `1px solid ${color.warnBorder}`, textAlign: "center" }}>
        <div style={{ fontSize: 13, fontWeight: 600, color: color.warnText }}>只读 · 未鉴权</div>
        <div style={{ marginTop: 4, fontSize: 11.5, color: color.warnText, lineHeight: 1.7 }}>此部署为敞开只读,无需登录即可浏览与预览,内容仍在隔离沙箱中渲染。</div>
      </div>
      <PrimaryBtn label="进入只读浏览" onClick={() => d({ t: "screen", v: "app" })} />
    </>
  );
}

function ErrorPane({ title, desc }: { title: string; desc: string }) {
  const { d } = useStore();
  return (
    <>
      <div style={{ marginTop: 6, display: "flex", flexDirection: "column", alignItems: "center", gap: 8, padding: "6px 0" }}>
        <ErrorCircle />
        <div style={{ fontSize: 13.5, fontWeight: 600, color: color.ink3 }}>{title}</div>
        <div style={{ fontSize: 12, color: color.muted2, textAlign: "center", lineHeight: 1.7 }}>{desc}</div>
      </div>
      <button onClick={() => d({ t: "loginVariant", v: "login" })} className="ghost-btn hoverable" style={{ ...primaryStyle, background: "#fff", color: color.ink3, border: `1px solid ${color.borderInput}`, marginTop: 12 }}>
        返回登录
      </button>
    </>
  );
}

// ── 原语 ──
function Field({ label, type, value, onChange, placeholder, autoFocus }: { label: string; type: string; value: string; onChange: (v: string) => void; placeholder?: string; autoFocus?: boolean }) {
  return (
    <label style={{ width: "100%", marginTop: 4, display: "block" }}>
      <span style={{ fontSize: 11.5, color: color.muted2 }}>{label}</span>
      <input
        type={type}
        value={value}
        autoFocus={autoFocus}
        onChange={(e) => onChange(e.target.value)}
        placeholder={placeholder}
        style={{ marginTop: 4, width: "100%", height: 38, border: `1px solid ${color.border2}`, borderRadius: radius.md, padding: "0 11px", fontSize: 13, outline: "none", background: "#F7F7F4" }}
      />
    </label>
  );
}

const primaryStyle = { width: "100%", height: 38, borderRadius: radius.md, border: "none", background: color.brand, color: "#fff", fontSize: 13, fontWeight: 500 } as const;

function PrimaryBtn({ label, onClick, disabled }: { label: string; onClick: () => void; disabled?: boolean }) {
  return (
    <button
      onClick={onClick}
      disabled={disabled}
      className={disabled ? undefined : "brand-btn hoverable"}
      style={{ ...primaryStyle, marginTop: 14, background: disabled ? "#D8DAD3" : color.brand, cursor: disabled ? "not-allowed" : "pointer" }}
    >
      {label}
    </button>
  );
}
