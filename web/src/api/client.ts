// 真实后端 API 客户端(对接 shelf-server /api/*)。
// 与 src/mock/api.ts 语义一致,可整体替换 mock。带 cookie(credentials:include)+ CSRF 双提交。
// 基址:VITE_API_BASE;缺省跟随页面 hostname:8080。生产默认由后端同源托管前端。

const BASE: string =
  (import.meta as unknown as { env?: Record<string, string> }).env?.VITE_API_BASE ??
  (typeof window !== "undefined"
    ? `http://${window.location.hostname}:8080`
    : "http://127.0.0.1:8080");

let csrf = "";

export interface ApiError {
  status: number;
  error: string;
}

async function req<T>(path: string, method = "GET", body?: unknown): Promise<T> {
  const headers: Record<string, string> = {};
  if (method !== "GET") {
    if (csrf) headers["X-CSRF"] = csrf;
    if (body !== undefined) headers["Content-Type"] = "application/json";
  }
  const res = await fetch(BASE + path, {
    method,
    credentials: "include",
    headers,
    body: body !== undefined ? JSON.stringify(body) : undefined,
  });
  const text = await res.text();
  const json = text ? JSON.parse(text) : {};
  if (!res.ok) {
    throw { status: res.status, error: json.error ?? res.statusText } as ApiError;
  }
  return json as T;
}

export interface Me {
  email: string;
  role: "admin" | "reviewer";
  csrf: string;
}

export const client = {
  base: BASE,

  // ── 鉴权 ──
  register: (invite: string, email: string) =>
    req<{ ok: boolean; message: string }>("/api/auth/register", "POST", { invite, email }),
  setPassword: (token: string, password: string, password2: string) =>
    req<{ ok: boolean; email: string; role: string }>("/api/auth/set-password", "POST", { token, password, password2 }),
  login: (email: string, password: string) =>
    req<{ ok: boolean; email: string; role: string }>("/api/auth/login", "POST", { email, password }),
  logout: () => req<{ ok: boolean }>("/api/auth/logout", "POST", {}),
  async me(): Promise<Me> {
    const m = await req<Me>("/api/me");
    csrf = m.csrf ?? csrf; // 缓存 CSRF 供 mutation 使用
    return m;
  },

  // ── 目录/文件 ──
  tree: () => req<{ folders: Array<{ id: string; parentId: string | null; name: string; fileCount: number }> }>("/api/tree"),
  listNodes: (folderId: string) => req<{ nodes: unknown[] }>(`/api/folders/${folderId}/nodes`),
  getNode: (id: string) => req<unknown>(`/api/nodes/${id}`),
  createNode: (folderId: string, name: string, contentBase64: string) =>
    req<{ id: string }>("/api/nodes", "POST", { folderId, name, content: contentBase64 }),
  rename: (id: string, name: string, expectedRevision?: number) =>
    req<unknown>(`/api/nodes/${id}`, "PATCH", { name, expectedRevision }),
  move: (id: string, folderId: string, expectedRevision?: number) =>
    req<unknown>(`/api/nodes/${id}`, "PATCH", { folderId, expectedRevision }),
  deleteNode: (id: string, expectedRevision?: number) =>
    req<{ ok: boolean; unpublished: boolean }>(`/api/nodes/${id}`, "DELETE", { expectedRevision }),
  replaceVersion: (id: string, name: string, contentBase64: string) =>
    req<unknown>(`/api/nodes/${id}/versions`, "POST", { name, content: contentBase64 }),
  publish: (id: string, mode: "pinned" | "latest") =>
    req<{ publicSlug: string; publicUrl: string }>(`/api/nodes/${id}/publish`, "POST", { mode }),
  unpublish: (id: string) => req<{ ok: boolean }>(`/api/nodes/${id}/unpublish`, "POST", {}),
  preview: (id: string) => req<{ previewStatus: string; sbxUrl?: string; name: string; type: string }>(`/api/nodes/${id}/preview`),
  downloadUrl: (id: string) => `${BASE}/api/nodes/${id}/download`,
  createFolder: (parentId: string | null, name: string) =>
    req<{ id: string }>("/api/folders", "POST", { parentId, name }),
  deleteFolder: (id: string, cascade = true) =>
    req<{ ok: boolean }>(`/api/folders/${id}${cascade ? "?cascade=1" : ""}`, "DELETE"),
  createInvite: (admin = false) =>
    req<{ ok: boolean; inviteUrl: string }>(`/api/invites${admin ? "?admin=1" : ""}`, "POST", {}),
  publicShell: (slug: string) => req<{ previewStatus: string; name: string; sbxUrl?: string }>(`/p/${slug}`),

  // 测试辅助:注入 CSRF(平时由 me() 缓存)
  _setCsrf: (v: string) => {
    csrf = v;
  },
};
