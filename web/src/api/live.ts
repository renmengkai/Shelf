// Live 效果层 —— 组件只派发语义动作;本层在 LIVE 模式拦截它们,调用真实后端(client.ts),
// 再以纯 action 回写 store。mock/vitest 模式不经过本层,reducer 保留原型语义。
import { client, type ApiError } from "./client";
import type { Action, State } from "../store/store";
import type { FileNode, Folder, NormalizedType, PreviewStatus, PublicMode } from "../mock/types";

// vitest 下 MODE === "test" 走 mock;浏览器运行始终走真实后端。
export const LIVE =
  typeof window !== "undefined" &&
  (import.meta as unknown as { env?: { MODE?: string } }).env?.MODE !== "test";

type D = (a: Action) => void;
type Get = () => State;

// ── DTO 映射(server node_json → FileNode)──
interface NodeDto {
  id: string;
  name: string;
  folderId: string;
  type: string;
  previewStatus: string;
  versionId: string;
  blobSha: string;
  sizeBytes: number;
  updated: string;
  publicMode: string;
  publicSlug: string | null;
  canDownload: boolean;
  publishedBy: string | null;
  publishedAt: string | null;
}

function fmtTime(s: string | null | undefined): string {
  return (s ?? "").replace("T", " ").slice(0, 16);
}

export function mapNode(j: unknown): FileNode {
  const d = j as NodeDto;
  const pub = (d.publicMode ?? "none") as PublicMode;
  return {
    id: d.id,
    folderId: d.folderId,
    name: d.name,
    type: (d.type || "txt") as NormalizedType,
    versionId: d.versionId ?? "",
    blobSha: d.blobSha ?? "",
    sizeBytes: d.sizeBytes ?? 0,
    updated: fmtTime(d.updated),
    previewStatus: (d.previewStatus || "pending") as PreviewStatus,
    // 服务端已算好本人有效下载权限(§9/DOWNLOAD-*),直接作为覆盖值
    allowDownload: d.canDownload,
    publicMode: pub,
    publish:
      pub !== "none"
        ? {
            mode: pub,
            slug: d.publicSlug ?? "",
            versionId: d.versionId ?? "",
            blobSha: d.blobSha ?? "",
            publishedBy: d.publishedBy ?? "—",
            publishedAt: fmtTime(d.publishedAt),
            visibilityVersion: 0, // 服务端不下发,仅撤销时 bump;展示层可忽略
          }
        : undefined,
  };
}

function mapFolder(j: { id: string; parentId: string | null; name: string; fileCount: number }): Folder {
  return { id: j.id, parentId: j.parentId, name: j.name, fileCount: j.fileCount };
}

function errMsg(e: unknown): string {
  const a = e as ApiError;
  if (a && typeof a.status === "number") return a.error || `请求失败(${a.status})`;
  return e instanceof Error ? e.message : "网络异常";
}
function errStatus(e: unknown): number {
  const a = e as ApiError;
  return a && typeof a.status === "number" ? a.status : 0;
}
const toast = (text: string): Action => ({ t: "toast", text });
const toastErr = (e: unknown): Action => toast(errMsg(e));

// ── 数据装载 ──
async function loadTree(d: D) {
  const r = await client.tree();
  d({ t: "srvTree", folders: r.folders.map(mapFolder) });
}

async function loadNodes(d: D, folderId: string) {
  if (!folderId) return;
  try {
    const r = await client.listNodes(folderId);
    d({ t: "srvNodes", folderId, files: (r.nodes as unknown[]).map(mapNode) });
  } catch (e) {
    d({ t: "listState", v: errStatus(e) === 403 ? "forbidden" : "error" });
  }
}

async function refreshNode(d: D, id: string) {
  const node = await client.getNode(id);
  d({ t: "srvNode", node: mapNode(node) });
}

async function loadPublic(d: D, slug: string) {
  d({ t: "publicLoaded", v: { state: "loading" } });
  try {
    const r = (await client.publicShell(slug)) as {
      previewStatus: string;
      name: string;
      sbxUrl?: string;
      type?: string;
      mode?: string;
    };
    d({
      t: "publicLoaded",
      v: {
        state: "ready",
        name: r.name,
        previewStatus: r.previewStatus,
        sbxUrl: r.sbxUrl,
        type: (r.type || "txt") as NormalizedType,
        mode: r.mode,
      },
    });
  } catch {
    d({ t: "publicLoaded", v: { state: "gone" } });
  }
}

async function loadWorkspace(get: Get, d: D) {
  await loadTree(d);
  await loadNodes(d, get().currentFolderId);
}

// ── 启动:按 URL 分流(邀请注册 / magic 设密码 / 公开直链 / 会话回访)──
export async function boot(get: Get, d: D) {
  const loc = window.location;
  const qs = new URLSearchParams(loc.search);
  const path = loc.pathname;

  if (path.endsWith("/register") && qs.get("invite")) {
    d({ t: "setTokens", invite: qs.get("invite")! });
    d({ t: "loginVariant", v: "register" });
    d({ t: "bootReady" });
    return;
  }
  const magic = qs.get("token") ?? qs.get("magic_token");
  if (path.endsWith("/set-password") && magic) {
    d({ t: "setTokens", magic });
    d({ t: "loginVariant", v: "setpw" });
    d({ t: "bootReady" });
    return;
  }
  const pm = path.match(/\/p\/([A-Za-z0-9_-]+)/);
  if (pm) {
    d({ t: "screen", v: "public" });
    d({ t: "bootReady" });
    await loadPublic(d, pm[1]);
    return;
  }
  try {
    const me = await client.me();
    d({ t: "meLoaded", me: { email: me.email, role: me.role } });
    await loadWorkspace(get, d);
  } catch {
    d({ t: "meLoaded", me: null }); // 401 → 登录屏
  } finally {
    d({ t: "bootReady" });
  }
}

// ── 语义动作 → 真实后端 ──
type Handler = (a: Action, get: Get, d: D) => Promise<void> | void;

const HANDLERS: Partial<Record<Action["t"], Handler>> = {
  selectFolder(a, _get, d) {
    d(a);
    if (a.t === "selectFolder") void loadNodes(d, a.id);
  },

  async selectFile(a, _get, d) {
    d(a);
    if (a.t !== "selectFile" || !a.id) return;
    const id = a.id;
    d({ t: "previewLoaded", p: { nodeId: id, status: "loading" } });
    try {
      const r = await client.preview(id);
      d({ t: "previewLoaded", p: { nodeId: id, status: r.previewStatus as PreviewStatus, sbxUrl: r.sbxUrl } });
    } catch {
      d({ t: "previewLoaded", p: { nodeId: id, status: "failed" } });
    }
  },

  closePreview(a, _get, d) {
    d(a);
    d({ t: "previewLoaded", p: null });
  },

  async listState(a, get, d) {
    d(a); // 错误态重试按钮派发 normal → 真正重新拉取
    if (a.t === "listState" && a.v === "normal") {
      await loadTree(d);
      await loadNodes(d, get().currentFolderId);
    }
  },

  async commitNewFolder(_a, get, d) {
    const st = get();
    const name = st.newFolderVal.trim();
    d({ t: "closeNewFolderInput" });
    if (!name) return;
    try {
      await client.createFolder(st.currentFolderId || null, name);
      await loadTree(d);
      d(toast(`已创建文件夹「${name}」`));
    } catch (e) {
      d(toastErr(e));
    }
  },

  async commitRename(_a, get, d) {
    const st = get();
    const id = st.renameId;
    const name = st.renameVal.trim();
    d({ t: "renameClosed" });
    if (!id || !name) return;
    try {
      await client.rename(id, name);
      await loadNodes(d, get().currentFolderId);
      d(toast("已重命名"));
    } catch (e) {
      d(toastErr(e));
    }
  },

  async doMove(a, get, d) {
    if (a.t !== "doMove") return;
    const id = get().move.nodeId;
    d({ t: "closeMove" });
    if (!id) return;
    try {
      await client.move(id, a.folderId);
      await loadNodes(d, get().currentFolderId);
      await loadTree(d);
      d(toast("已移动"));
    } catch (e) {
      d(toastErr(e));
    }
  },

  async doConfirm(_a, get, d) {
    const st = get();
    const c = st.confirm;
    if (c.kind === "delete" && c.nodeId) {
      const n = st.db.files.find((f) => f.id === c.nodeId);
      if (c.word !== "DELETE" && c.word !== n?.name) return;
      d({ t: "closeConfirm" });
      try {
        const r = await client.deleteNode(c.nodeId);
        d({ t: "srvRemoveNode", id: c.nodeId });
        await loadTree(d);
        d(toast(r.unpublished ? "已删除并自动撤销公开" : "已删除"));
      } catch (e) {
        d(toastErr(e));
      }
      return;
    }
    if (c.kind === "deleteFolder" && c.nodeId) {
      const f = st.db.folders.find((x) => x.id === c.nodeId);
      if (!f || f.parentId === null || (c.word !== "DELETE" && c.word !== f.name)) return;
      d({ t: "closeConfirm" });
      try {
        await client.deleteFolder(c.nodeId, true);
        d({ t: "srvRemoveFolder", id: c.nodeId });
        await loadTree(d);
        await loadNodes(d, get().currentFolderId);
        d(toast("已删除文件夹"));
      } catch (e) {
        d(toastErr(e));
      }
      return;
    }
    if (c.kind === "replace") {
      d({ t: "closeConfirm" });
      d({ t: "openUpload" });
      d({ t: "uploadReplace", id: c.nodeId });
      return;
    }
    if (c.kind === "adminInvite") {
      if (c.word !== "ADMIN") return;
      d({ t: "closeConfirm" });
      try {
        const r = await client.createInvite(true);
        await copyText(r.inviteUrl, "已创建管理员邀请并复制链接", d);
      } catch (e) {
        d(toastErr(e));
      }
      return;
    }
    d({ t: "closeConfirm" });
    d(toast("已执行"));
  },

  async doPublish(_a, get, d) {
    const p = get().publish;
    if (!p.nodeId || p.confirmWord !== "PUBLIC") return;
    try {
      const r = await client.publish(p.nodeId, p.mode);
      await refreshNode(d, p.nodeId);
      d({
        t: "publishDone",
        nodeId: p.nodeId,
        publicUrl: r.publicUrl || `${window.location.origin}/p/${r.publicSlug}`,
      });
      d(toast("已发布公开链接"));
    } catch (e) {
      d(toastErr(e));
    }
  },

  async doUnpublish(_a, get, d) {
    const id = get().publish.nodeId;
    if (!id) return;
    try {
      await client.unpublish(id);
      await refreshNode(d, id);
      d({ t: "closePublish" });
      d(toast("已撤销公开,旧链接立即失效"));
    } catch (e) {
      d(toastErr(e));
    }
  },

  toggleAllowDl(_a, _get, d) {
    d({ t: "closeMenus" });
    d(toast("单文件下载开关暂未开放"));
  },

  async authLogin(_a, get, d) {
    const st = get();
    d({ t: "authBusy", v: true });
    try {
      await client.login(st.authEmail.trim(), st.authPw1);
      const me = await client.me();
      d({ t: "meLoaded", me: { email: me.email, role: me.role } });
      await loadWorkspace(get, d);
    } catch (e) {
      d({ t: "authBusy", v: false });
      d({ t: "authError", v: errStatus(e) === 401 ? "邮箱或密码错误" : errMsg(e) });
    }
  },

  async authRegister(_a, get, d) {
    const st = get();
    if (!st.inviteToken) {
      d({ t: "authError", v: "邀请链接不完整,请使用管理员发给你的完整邀请链接进入" });
      return;
    }
    d({ t: "authBusy", v: true });
    try {
      await client.register(st.inviteToken, st.authEmail.trim());
      d({ t: "authBusy", v: false });
      d({ t: "loginVariant", v: "sent" });
    } catch (e) {
      d({ t: "authBusy", v: false });
      const status = errStatus(e);
      if (status === 403 || status === 404 || status === 410) d({ t: "loginVariant", v: "invalid" });
      else d({ t: "authError", v: errMsg(e) });
    }
  },

  async authSetPw(_a, get, d) {
    const st = get();
    if (!st.magicToken) {
      d({ t: "authError", v: "认证链接不完整,请从邮件中的完整链接进入本页" });
      return;
    }
    d({ t: "authBusy", v: true });
    try {
      await client.setPassword(st.magicToken, st.authPw1, st.authPw2);
      const me = await client.me();
      window.history.replaceState(null, "", "/");
      d({ t: "meLoaded", me: { email: me.email, role: me.role } });
      await loadWorkspace(get, d);
    } catch (e) {
      d({ t: "authBusy", v: false });
      const status = errStatus(e);
      if (status === 403 || status === 404 || status === 410) d({ t: "loginVariant", v: "invalid" });
      else d({ t: "authError", v: errMsg(e) });
    }
  },

  async authLogout() {
    try {
      await client.logout();
    } catch {
      // 忽略:无论如何回到登录页
    }
    window.location.href = window.location.origin;
  },

  download(a, _get, d) {
    if (a.t !== "download") return;
    window.open(client.downloadUrl(a.id), "_blank");
    d(toast("开始下载"));
  },

  async copy(a, _get, d) {
    if (a.t !== "copy") return;
    await copyText(a.text, a.note ?? "已复制链接", d);
  },

  async createInvite(a, _get, d) {
    if (a.t !== "createInvite") return;
    try {
      const r = await client.createInvite(a.admin);
      await copyText(r.inviteUrl, a.admin ? "已创建管理员邀请并复制链接" : "已创建查阅人邀请并复制链接", d);
    } catch (e) {
      d(toastErr(e));
    }
  },

  async uploadFile(a, get, d) {
    if (a.t !== "uploadFile") return;
    const st = get();
    const replaceId = st.uploadReplaceId;
    if (!replaceId && !st.currentFolderId) {
      d({ t: "uploadError", v: "请先创建文件夹再上传" });
      return;
    }
    d({ t: "uploadError", v: "" });
    d({ t: "uploadStage", v: "loading" });
    try {
      const b64 = await fileToB64(a.file);
      d({ t: "uploadStage", v: "converting" });
      if (replaceId) await client.replaceVersion(replaceId, a.file.name, b64);
      else await client.createNode(st.currentFolderId, a.file.name, b64);
      await loadNodes(d, get().currentFolderId);
      await loadTree(d);
      d({ t: "uploadStage", v: "done" });
    } catch (e) {
      d({ t: "uploadStage", v: "idle" });
      d({ t: "uploadError", v: errMsg(e) });
    }
  },
};

async function copyText(text: string, okMessage: string, d: D) {
  try {
    await navigator.clipboard.writeText(text);
    d(toast(okMessage));
  } catch {
    d(toast("复制失败:浏览器未授权剪贴板"));
  }
}

function fileToB64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const r = new FileReader();
    r.onerror = () => reject(new Error("读取文件失败"));
    r.onload = () => {
      const url = String(r.result ?? "");
      const i = url.indexOf(",");
      resolve(i >= 0 ? url.slice(i + 1) : url);
    };
    r.readAsDataURL(file);
  });
}

/** 包装 dispatch:命中语义动作走真实后端,其余进 reducer。 */
export function liveDispatch(raw: D, get: Get): D {
  return (a: Action) => {
    const h = HANDLERS[a.t];
    if (h) void h(a, get, raw);
    else raw(a);
  };
}
