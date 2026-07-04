// 领域类型 —— 对齐 SDD §6 数据模型与 §7 状态机。
// node_id 只是内部引用,不展示给用户(设计提示词硬约束)。

export type Role = "admin" | "reviewer" | "public";
export type DeployMode = "tunnel" | "lan";

// §7 version.preview_status
export type PreviewStatus =
  | "pending"
  | "converting"
  | "ready"
  | "failed"
  | "unsafe"
  | "unsupported"
  | "download_only";

// 预览渲染分类(magic-byte 校验后的 normalized_type 归并)
export type NormalizedType =
  | "pdf"
  | "md"
  | "txt"
  | "json"
  | "csv"
  | "image"
  | "video"
  | "office";

// §11 public_mode
export type PublicMode = "none" | "pinned" | "latest";

export interface Folder {
  id: string;
  parentId: string | null;
  name: string;
  // live:服务端 /api/tree 直接下发计数(未加载文件夹也有准确值)
  fileCount?: number;
}

export interface PublishInfo {
  mode: Exclude<PublicMode, "none">;
  slug: string;
  versionId: string;
  blobSha: string;
  publishedBy: string;
  publishedAt: string;
  visibilityVersion: number;
}

export interface FileNode {
  id: string;
  folderId: string;
  name: string;
  type: NormalizedType;
  versionId: string;
  blobSha: string;
  sizeBytes: number;
  updated: string;
  previewStatus: PreviewStatus;
  // 预览示例内容(mock 用):文本/表格/markdown 等
  sample?: string;
  failReason?: string;
  // 下载策略(DOWNLOAD-4:per-node allow_download 覆盖默认)
  allowDownload?: boolean | null;
  // 公开态
  publicMode: PublicMode;
  publish?: PublishInfo;
  updatedBadge?: boolean; // "已更新"
}

export type TreeNode = Folder & { children: string[]; fileCount: number };

// §16 API 结果包装(mock)
export type ApiResult<T> =
  | { ok: true; data: T }
  | { ok: false; status: number; error: string };
