import { describe, it, expect, vi, beforeEach } from "vitest";
import { client } from "../api/client";

// 真实后端客户端:用 mock fetch 验证请求契约(URL/method/body/凭据/CSRF)。
function mockFetch(status: number, json: unknown) {
  return vi.fn(async (_url: string, _init?: RequestInit) => ({
    ok: status >= 200 && status < 300,
    status,
    statusText: "",
    text: async () => JSON.stringify(json),
  }));
}

beforeEach(() => {
  vi.restoreAllMocks();
});

describe("api client 请求契约", () => {
  it("me() 缓存 CSRF,后续 mutation 带 X-CSRF 且 credentials:include", async () => {
    const f = mockFetch(200, { email: "a@x.com", role: "admin", csrf: "TOKEN123" });
    vi.stubGlobal("fetch", f as unknown as typeof fetch);
    const me = await client.me();
    expect(me.role).toBe("admin");
    const [meUrl, meInit] = f.mock.calls[0];
    expect(meUrl).toContain("/api/me");
    expect((meInit as RequestInit).credentials).toBe("include");

    // publish 是 mutation → 带 X-CSRF: TOKEN123
    const f2 = mockFetch(200, { publicSlug: "sh-1", publicUrl: "http://x/p/sh-1" });
    vi.stubGlobal("fetch", f2 as unknown as typeof fetch);
    await client.publish("n_1", "pinned");
    const [pubUrl, pubInit] = f2.mock.calls[0];
    expect(pubUrl).toContain("/api/nodes/n_1/publish");
    expect((pubInit as RequestInit).method).toBe("POST");
    const headers = (pubInit as RequestInit).headers as Record<string, string>;
    expect(headers["X-CSRF"]).toBe("TOKEN123");
    expect(JSON.parse((pubInit as RequestInit).body as string)).toEqual({ mode: "pinned" });
  });

  it("login POST 到 /api/auth/login 且带 body", async () => {
    const f = mockFetch(200, { ok: true, email: "a@x.com", role: "reviewer" });
    vi.stubGlobal("fetch", f as unknown as typeof fetch);
    await client.login("a@x.com", "pw");
    const [url, init] = f.mock.calls[0];
    expect(url).toContain("/api/auth/login");
    expect((init as RequestInit).method).toBe("POST");
    expect(JSON.parse((init as RequestInit).body as string)).toEqual({ email: "a@x.com", password: "pw" });
  });

  it("tree GET 无 CSRF 头", async () => {
    const f = mockFetch(200, { folders: [] });
    vi.stubGlobal("fetch", f as unknown as typeof fetch);
    await client.tree();
    const [url, init] = f.mock.calls[0];
    expect(url).toContain("/api/tree");
    const headers = ((init as RequestInit).headers ?? {}) as Record<string, string>;
    expect(headers["X-CSRF"]).toBeUndefined();
  });

  it("非 2xx 抛 ApiError", async () => {
    vi.stubGlobal("fetch", mockFetch(401, { error: "未认证" }) as unknown as typeof fetch);
    await expect(client.tree()).rejects.toMatchObject({ status: 401, error: "未认证" });
  });

  it("downloadUrl 拼接后端地址", () => {
    expect(client.downloadUrl("n_9")).toContain("/api/nodes/n_9/download");
  });

  it("deleteFolder DELETE 到 /api/folders/{id}?cascade=1", async () => {
    const f = mockFetch(200, { ok: true });
    vi.stubGlobal("fetch", f as unknown as typeof fetch);
    await client.deleteFolder("f_1");
    const [url, init] = f.mock.calls[0];
    expect(url).toContain("/api/folders/f_1?cascade=1");
    expect((init as RequestInit).method).toBe("DELETE");
  });

  it("createInvite POST 到 /api/invites,管理员邀请带 admin 查询参数", async () => {
    const f = mockFetch(200, { ok: true, inviteUrl: "http://x/register?invite=t" });
    vi.stubGlobal("fetch", f as unknown as typeof fetch);
    await client.createInvite(true);
    const [url, init] = f.mock.calls[0];
    expect(url).toContain("/api/invites?admin=1");
    expect((init as RequestInit).method).toBe("POST");
  });
});
