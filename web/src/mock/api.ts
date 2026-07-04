// Mock API 层 —— 结构与鉴权语义对齐 SDD §9 路由矩阵 / §11 public / §7 状态机 / DOWNLOAD-*。
// 目的:让前端与「真实后端」解耦,后续可整层替换为 fetch;并作为路由矩阵的可测试单元。
import { files as seedFiles, folders as seedFolders } from "./data";
import type {
  ApiResult,
  DeployMode,
  FileNode,
  Folder,
  PublicMode,
  Role,
} from "./types";

export interface Session {
  role: Role; // public 视为匿名直链访问
  authed: boolean; // reviewer/admin true;public/open false
  openReadonly: boolean; // lan open=true 敞开只读
}

export interface Db {
  folders: Folder[];
  files: FileNode[];
  // 下载默认(shelf.toml [download],DOWNLOAD-1/2/3 冻结默认)
  downloadDefaults: { reviewer: boolean; admin: boolean; public: boolean };
  mode: DeployMode;
}

export function freshDb(mode: DeployMode = "tunnel"): Db {
  return {
    folders: seedFolders.map((f) => ({ ...f })),
    files: seedFiles.map((f) => ({ ...f, publish: f.publish && { ...f.publish } })),
    downloadDefaults: { reviewer: false, admin: true, public: false },
    mode,
  };
}

type Err = { ok: false; status: number; error: string };

const ok = <T>(data: T): ApiResult<T> => ({ ok: true, data });
const err = (status: number, error: string): Err => ({
  ok: false,
  status,
  error,
});

function requireAuth(s: Session): Err | null {
  // 需鉴权模式下匿名 → 401;open 敞开只读放行读路由
  if (s.authed || s.openReadonly) return null;
  return err(401, "未认证");
}
function requireAdmin(s: Session): Err | null {
  const a = requireAuth(s);
  if (a) return a;
  if (s.role !== "admin") return err(403, "需要管理员权限");
  return null;
}

// DOWNLOAD-1/2/3 + DOWNLOAD-4(per-node 覆盖)
export function canDownload(db: Db, s: Session, node: FileNode): boolean {
  if (node.previewStatus === "unsafe") return s.role === "admin"; // 仅 admin 隔离下载
  if (typeof node.allowDownload === "boolean") return node.allowDownload;
  if (s.role === "admin") return db.downloadDefaults.admin;
  if (s.role === "reviewer") return db.downloadDefaults.reviewer;
  return db.downloadDefaults.public;
}

export const api = {
  // GET /api/me —— 仅供前端决定控件显隐,从不作为授权依据
  me(s: Session): ApiResult<{ role: Role }> {
    const a = requireAuth(s);
    if (a) return a;
    return ok({ role: s.role });
  },

  // GET /api/tree —— TREE-1:v1 匿名 401(无 gallery)
  tree(db: Db, s: Session): ApiResult<{ folders: Folder[] }> {
    const a = requireAuth(s);
    if (a) return a;
    return ok({ folders: db.folders });
  },

  listFolder(db: Db, s: Session, folderId: string): ApiResult<FileNode[]> {
    const a = requireAuth(s);
    if (a) return a;
    return ok(db.files.filter((f) => f.folderId === folderId));
  },

  node(db: Db, s: Session, id: string): ApiResult<FileNode> {
    const a = requireAuth(s);
    if (a) return a;
    const n = db.files.find((f) => f.id === id);
    return n ? ok(n) : err(404, "不存在");
  },

  // GET /api/nodes/{id}/download —— 默认 403*,按策略/覆盖开
  download(db: Db, s: Session, id: string): ApiResult<{ disposition: string }> {
    const a = requireAuth(s);
    if (a) return a;
    const n = db.files.find((f) => f.id === id);
    if (!n) return err(404, "不存在");
    if (!canDownload(db, s, n)) return err(403, "下载未开启");
    return ok({ disposition: "attachment" }); // 原件永远 attachment
  },

  // POST /api/nodes(上传)—— reviewer 403 / admin 200
  createNode(
    db: Db,
    s: Session,
    input: { folderId: string; name: string; type: FileNode["type"] },
  ): ApiResult<FileNode> {
    const a = requireAdmin(s);
    if (a) return a;
    const n: FileNode = {
      id: "n_" + Math.random().toString(36).slice(2, 8),
      folderId: input.folderId,
      name: input.name,
      type: input.type,
      versionId: "v_1",
      blobSha: "sha256:" + Math.random().toString(16).slice(2, 14),
      sizeBytes: 1024,
      updated: "刚刚",
      previewStatus: "converting",
      publicMode: "none",
    };
    db.files.push(n);
    return ok(n);
  },

  rename(db: Db, s: Session, id: string, name: string): ApiResult<FileNode> {
    const a = requireAdmin(s);
    if (a) return a;
    const n = db.files.find((f) => f.id === id);
    if (!n) return err(404, "不存在");
    n.name = name; // FS-1:node_id 不变
    return ok(n);
  },

  move(db: Db, s: Session, id: string, folderId: string): ApiResult<FileNode> {
    const a = requireAdmin(s);
    if (a) return a;
    const n = db.files.find((f) => f.id === id);
    if (!n) return err(404, "不存在");
    n.folderId = folderId;
    return ok(n);
  },

  // DELETE —— 软删 + 删除联动(DELETE-1..5:删 public 自动 unpublish + bump vv)
  remove(db: Db, s: Session, id: string): ApiResult<{ unpublished: boolean }> {
    const a = requireAdmin(s);
    if (a) return a;
    const idx = db.files.findIndex((f) => f.id === id);
    if (idx < 0) return err(404, "不存在");
    const n = db.files[idx];
    const wasPublic = n.publicMode !== "none";
    db.files.splice(idx, 1);
    return ok({ unpublished: wasPublic });
  },

  createFolder(
    db: Db,
    s: Session,
    parentId: string,
    name: string,
  ): ApiResult<Folder> {
    const a = requireAdmin(s);
    if (a) return a;
    const f: Folder = {
      id: "f_" + Math.random().toString(36).slice(2, 8),
      parentId,
      name,
    };
    db.folders.push(f);
    return ok(f);
  },

  deleteFolder(db: Db, s: Session, id: string, cascade = true): ApiResult<{ ok: boolean }> {
    const a = requireAdmin(s);
    if (a) return a;
    const root = db.folders.find((f) => f.id === id);
    if (!root) return err(404, "不存在");
    if (root.parentId === null) return err(400, "不能删除根文件夹");
    const ids = new Set<string>();
    const walk = (folderId: string) => {
      ids.add(folderId);
      for (const f of db.folders.filter((x) => x.parentId === folderId)) walk(f.id);
    };
    walk(id);
    const nonEmpty = db.files.some((f) => ids.has(f.folderId)) || db.folders.some((f) => f.parentId === id);
    if (nonEmpty && !cascade) return err(409, "文件夹非空,需 cascade");
    db.files = db.files.filter((f) => !ids.has(f.folderId));
    db.folders = db.folders.filter((f) => !ids.has(f.id));
    return ok({ ok: true });
  },

  // POST /api/nodes/{id}/publish —— pinned/latest,记发布留痕
  publish(
    db: Db,
    s: Session,
    id: string,
    mode: Exclude<PublicMode, "none">,
  ): ApiResult<FileNode> {
    const a = requireAdmin(s);
    if (a) return a;
    const n = db.files.find((f) => f.id === id);
    if (!n) return err(404, "不存在");
    const prevVv = n.publish?.visibilityVersion ?? 0;
    n.publicMode = mode;
    n.publish = {
      mode,
      slug: n.publish?.slug ?? "sh-" + n.id.slice(2),
      versionId: n.versionId,
      blobSha: n.blobSha,
      publishedBy: "林知远",
      publishedAt: "刚刚",
      visibilityVersion: prevVv + 1, // 每次变化 bump
    };
    return ok(n);
  },

  // POST /api/nodes/{id}/unpublish —— 失效 slug + bump vv → 旧 signed token 失效
  unpublish(db: Db, s: Session, id: string): ApiResult<FileNode> {
    const a = requireAdmin(s);
    if (a) return a;
    const n = db.files.find((f) => f.id === id);
    if (!n) return err(404, "不存在");
    n.publicMode = "none";
    if (n.publish)
      n.publish = { ...n.publish, visibilityVersion: n.publish.visibilityVersion + 1 };
    n.publish = undefined;
    return ok(n);
  },

  // GET /p/{slug} —— 公开预览壳;仅当仍指向 public node/version
  publicNode(db: Db, slug: string): ApiResult<FileNode> {
    const n = db.files.find((f) => f.publish?.slug === slug && f.publicMode !== "none");
    return n ? ok(n) : err(404, "链接不存在或已撤销");
  },
};
