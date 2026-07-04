import { describe, it, expect, beforeEach } from "vitest";
import { api, freshDb, canDownload, type Db, type Session } from "../mock/api";

const anon: Session = { role: "public", authed: false, openReadonly: false };
const reviewer: Session = { role: "reviewer", authed: true, openReadonly: false };
const admin: Session = { role: "admin", authed: true, openReadonly: false };
const open: Session = { role: "public", authed: false, openReadonly: true };

let db: Db;
beforeEach(() => {
  db = freshDb("tunnel");
});

describe("§9 路由权限矩阵(源侧鉴权)", () => {
  it("GET /api/tree —— 匿名 401(TREE-1),reviewer/admin 200", () => {
    expect(api.tree(db, anon).ok).toBe(false);
    expect((api.tree(db, anon) as { status: number }).status ?? 401).toBe(401);
    expect(api.tree(db, reviewer).ok).toBe(true);
    expect(api.tree(db, admin).ok).toBe(true);
  });

  it("open 敞开只读:匿名可读 tree/preview", () => {
    expect(api.tree(db, open).ok).toBe(true);
  });

  it("POST /api/nodes —— reviewer 403,admin 200", () => {
    const r = api.createNode(db, reviewer, { folderId: "f_arch", name: "x.txt", type: "txt" });
    expect(r.ok).toBe(false);
    expect((r as { status: number }).status).toBe(403);
    const a = api.createNode(db, admin, { folderId: "f_arch", name: "x.txt", type: "txt" });
    expect(a.ok).toBe(true);
  });

  it("POST publish/unpublish —— 匿名 401,reviewer 403,admin 200", () => {
    expect((api.publish(db, anon, "n_arch", "pinned") as { status: number }).status).toBe(401);
    expect((api.publish(db, reviewer, "n_arch", "pinned") as { status: number }).status).toBe(403);
    expect(api.publish(db, admin, "n_arch", "pinned").ok).toBe(true);
  });

  it("mutation(rename/move/delete)拒绝非 admin", () => {
    expect((api.rename(db, reviewer, "n_arch", "y") as { status: number }).status).toBe(403);
    expect((api.move(db, reviewer, "n_arch", "f_data") as { status: number }).status).toBe(403);
    expect((api.remove(db, reviewer, "n_arch") as { status: number }).status).toBe(403);
    expect((api.deleteFolder(db, reviewer, "f_arch") as { status: number }).status).toBe(403);
  });
});

describe("DOWNLOAD-* 下载策略(冻结默认 + per-node 覆盖)", () => {
  it("reviewer 默认 false,admin 默认 true", () => {
    const n = db.files.find((f) => f.id === "n_arch")!;
    expect(canDownload(db, reviewer, n)).toBe(false);
    expect(canDownload(db, admin, n)).toBe(true);
  });

  it("DOWNLOAD-4:per-node allow_download 覆盖默认", () => {
    const n = db.files.find((f) => f.id === "n_arch")!;
    n.allowDownload = true;
    expect(canDownload(db, reviewer, n)).toBe(true);
  });

  it("unsafe 文件仅 admin 可隔离下载", () => {
    const n = db.files.find((f) => f.id === "n_susp")!;
    expect(canDownload(db, reviewer, n)).toBe(false);
    expect(canDownload(db, admin, n)).toBe(true);
  });

  it("download 端点:reviewer 默认 403,admin 200", () => {
    expect((api.download(db, reviewer, "n_arch") as { status: number }).status).toBe(403);
    expect(api.download(db, admin, "n_arch").ok).toBe(true);
  });
});

describe("§11 public / DELETE 联动 / visibility_version", () => {
  it("publish 后 bump visibility_version,slug 可解析", () => {
    api.publish(db, admin, "n_arch", "pinned");
    const n = db.files.find((f) => f.id === "n_arch")!;
    expect(n.publicMode).toBe("pinned");
    expect(n.publish!.visibilityVersion).toBe(1);
    const slug = n.publish!.slug;
    expect(api.publicNode(db, slug).ok).toBe(true);
  });

  it("unpublish 后 /p/{slug} 返回 404(旧链接失效)", () => {
    api.publish(db, admin, "n_arch", "pinned");
    const slug = db.files.find((f) => f.id === "n_arch")!.publish!.slug;
    api.unpublish(db, admin, "n_arch");
    expect(api.publicNode(db, slug).ok).toBe(false);
    expect((api.publicNode(db, slug) as { status: number }).status).toBe(404);
  });

  it("DELETE-1:删除 public node 自动 unpublish", () => {
    // n_readme 初始即公开
    const r = api.remove(db, admin, "n_readme");
    expect(r.ok).toBe(true);
    expect((r as { data: { unpublished: boolean } }).data.unpublished).toBe(true);
    expect(api.publicNode(db, "sh-deliver-notes").ok).toBe(false);
  });

  it("删除文件夹:默认级联删除子文件夹与文件", () => {
    const r = api.deleteFolder(db, admin, "f_deliver");
    expect(r.ok).toBe(true);
    expect(db.folders.some((f) => f.id === "f_deliver" || f.id === "f_arch")).toBe(false);
    expect(db.files.some((f) => f.folderId === "f_deliver" || f.folderId === "f_arch")).toBe(false);
  });
});
