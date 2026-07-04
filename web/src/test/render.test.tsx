import { describe, it, expect } from "vitest";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import App from "../App";
import { APP_NAME_PLAIN } from "../brand";

describe("App 集成渲染", () => {
  it("默认渲染控制条与桌面主界面", () => {
    render(<App />);
    expect(screen.getByText("视角")).toBeInTheDocument();
    // admin 默认可见「上传」
    expect(screen.getByRole("button", { name: /上传/ })).toBeInTheDocument();
  });

  it("切到查阅人视角:admin 控件(上传/新建文件夹)不渲染", async () => {
    const u = userEvent.setup();
    render(<App />);
    await u.click(screen.getByRole("button", { name: "查阅人" }));
    expect(screen.queryByRole("button", { name: /上传/ })).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /新建文件夹/ })).not.toBeInTheDocument();
  });

  it("六态预览:选择失败文件展示 failed 且不回退 inline", async () => {
    const u = userEvent.setup();
    render(<App />);
    await u.click(screen.getByRole("button", { name: "失败" }));
    expect(screen.getByText("预览生成失败")).toBeInTheDocument();
    // 不回退 inline:失败态不出现预览 iframe
    expect(document.querySelector("iframe")).toBeNull();
  });

  it("六态预览:不安全文件对查阅人只显禁止态,无隔离下载", async () => {
    const u = userEvent.setup();
    render(<App />);
    await u.click(screen.getByRole("button", { name: "查阅人" }));
    await u.click(screen.getByRole("button", { name: "不安全" }));
    expect(screen.getByText(/已禁止预览/)).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /隔离下载/ })).not.toBeInTheDocument();
  });

  it("download_only 文件展示醒目下载,不出现预览 iframe", async () => {
    const u = userEvent.setup();
    render(<App />);
    await u.click(screen.getByRole("button", { name: "仅下载" }));
    expect(screen.getByText("此类型仅提供下载")).toBeInTheDocument();
    expect(document.querySelector("iframe")).toBeNull();
  });

  it("切到登录屏:呈现邮箱+密码回访登录(无微信)", async () => {
    const u = userEvent.setup();
    render(<App />);
    await u.click(screen.getByRole("button", { name: "登录" }));
    expect(screen.getByPlaceholderText("you@example.com")).toBeInTheDocument();
    expect(screen.getByPlaceholderText("登录密码")).toBeInTheDocument();
    expect(screen.queryByText(/微信/)).not.toBeInTheDocument();
  });

  it("邀请注册 → 发认证邮件 → 设密码(两次一致门禁)→ 进入查阅页", async () => {
    const u = userEvent.setup();
    render(<App />);
    await u.click(screen.getByRole("button", { name: "登录" }));
    await u.click(screen.getByRole("button", { name: "邀请注册" }));
    await u.type(screen.getByPlaceholderText("you@example.com"), "reviewer@autoforge.dev");
    await u.click(screen.getByRole("button", { name: "发送认证邮件" }));
    expect(screen.getByText("认证邮件已发送")).toBeInTheDocument();
    await u.click(screen.getByRole("button", { name: /打开邮件中的链接/ }));

    // 设密码:两次不一致 → 禁用
    const pw1 = screen.getByPlaceholderText("至少 10 位");
    const pw2 = screen.getByPlaceholderText("重复密码");
    await u.type(pw1, "correct-horse");
    await u.type(pw2, "different-xx");
    expect(screen.getByRole("button", { name: "完成注册并登录" })).toBeDisabled();
    // 一致且 ≥10 位 → 可提交
    await u.clear(pw2);
    await u.type(pw2, "correct-horse");
    const submit = screen.getByRole("button", { name: "完成注册并登录" });
    expect(submit).toBeEnabled();
    await u.click(submit);
    expect(document.querySelector('[data-screen="桌面-主界面"]')).toBeTruthy();
  });

  it("公开访客:直链有效呈现分享页,撤销态呈现 404", async () => {
    const u = userEvent.setup();
    render(<App />);
    await u.click(screen.getByRole("button", { name: "公开访客" }));
    expect(screen.getByText(new RegExp(`由 ${APP_NAME_PLAIN} 分享`))).toBeInTheDocument();
    await u.click(screen.getByRole("button", { name: "已撤销" }));
    expect(screen.getByText("链接不存在或已撤销")).toBeInTheDocument();
  });

  it("移动视口:渲染移动主界面框架", async () => {
    const u = userEvent.setup();
    render(<App />);
    await u.click(screen.getByRole("button", { name: "移动" }));
    const mob = document.querySelector('[data-screen="移动-主界面"]');
    expect(mob).toBeTruthy();
    // 移动端顶栏含角色标识
    expect(within(mob as HTMLElement).getByText("管理员")).toBeInTheDocument();
  });

  it("发布面板:确认词门禁禁用发布按钮", async () => {
    const u = userEvent.setup();
    render(<App />);
    // 选中 PDF 文件并点发布
    await u.click(screen.getByRole("button", { name: "PDF" }));
    await u.click(screen.getByRole("button", { name: "发布…" }));
    const pub = screen.getByRole("button", { name: "发布" });
    expect(pub).toBeDisabled();
  });
});
