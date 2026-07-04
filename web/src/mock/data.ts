import type { FileNode, Folder } from "./types";
import { APP_NAME } from "../brand";

// 真实感占位内容(中文文件名 / 文件夹层级),覆盖全部 preview_status 与类型。

export const PROJECT = {
  name: APP_NAME,
  subtitle: "机密交付物 · 指定查阅人只读查看",
} as const;

export const folders: Folder[] = [
  { id: "f_root", parentId: null, name: "全部文件" },
  { id: "f_deliver", parentId: "f_root", name: "交付文档" },
  { id: "f_arch", parentId: "f_deliver", name: "架构设计" },
  { id: "f_proto", parentId: "f_root", name: "原型与界面" },
  { id: "f_data", parentId: "f_root", name: "数据与报表" },
  { id: "f_archive", parentId: "f_root", name: "归档" },
];

const csvSample =
  "路由,方法,reviewer,admin\n/api/tree,GET,200,200\n/api/nodes/{id}/preview,GET,200,200\n/api/nodes/{id}/download,GET,policy,policy\n/api/nodes,POST,403,200\n/api/nodes/{id}/publish,POST,403,200\n/sbx/preview/{token},GET,403,403";

const mdSample = `# AutoForge 交付说明 v1.1

> 机密 · 仅供指定查阅人查看

## 1. 范围
本次交付覆盖 **本地内核** 与 **安全预览网关**,不含 pages / R2 适配层。

## 2. 安全不变量
1. 不信内容 —— 一切渲染经沙箱 + 断网 CSP
2. 不信网络 —— 逐请求源侧鉴权
3. 不信路径 —— 稳定 node_id 为唯一身份

## 3. 验收
\`shelf doctor routes\` 按路由矩阵逐格发真实请求。`;

const jsonSample = `{
  "project": "autoforge-shelf",
  "deploy": { "mode": "tunnel", "private": true },
  "auth": { "provider": "wechat", "invite_bind": true },
  "download": { "reviewer_default": false, "admin_default": true }
}`;

const txtSample = `[2026-07-04 09:12:03] serve start mode=lan app=127.0.0.1:8080 sbx=127.0.0.1:8081
[2026-07-04 09:12:03] catalog opened .shelf/state.sqlite
[2026-07-04 09:12:04] doctor security PASS (routes=14 verified)
[2026-07-04 09:12:07] audit chain verified offset=41822 head=sha256:9f2c…`;

export const files: FileNode[] = [
  {
    id: "n_readme",
    folderId: "f_deliver",
    name: "交付说明.md",
    type: "md",
    versionId: "v_7",
    blobSha: "sha256:9f2c4ab1d0e7",
    sizeBytes: 4210,
    updated: "今天 09:41",
    previewStatus: "ready",
    sample: mdSample,
    publicMode: "pinned",
    publish: {
      mode: "pinned",
      slug: "af-deliver-notes",
      versionId: "v_7",
      blobSha: "sha256:9f2c4ab1d0e7",
      publishedBy: "林知远",
      publishedAt: "今天 09:44",
      visibilityVersion: 3,
    },
    allowDownload: true,
  },
  {
    id: "n_arch",
    folderId: "f_arch",
    name: "系统架构总览.pdf",
    type: "pdf",
    versionId: "v_3",
    blobSha: "sha256:11ab77e2c904",
    sizeBytes: 862340,
    updated: "昨天 18:20",
    previewStatus: "ready",
    publicMode: "none",
  },
  {
    id: "n_matrix",
    folderId: "f_arch",
    name: "路由权限矩阵.csv",
    type: "csv",
    versionId: "v_2",
    blobSha: "sha256:5c1e90aa32b7",
    sizeBytes: 1180,
    updated: "昨天 16:02",
    previewStatus: "ready",
    sample: csvSample,
    publicMode: "none",
  },
  {
    id: "n_config",
    folderId: "f_arch",
    name: "shelf.toml.json",
    type: "json",
    versionId: "v_1",
    blobSha: "sha256:77d0c1b9e5aa",
    sizeBytes: 640,
    updated: "3 天前",
    previewStatus: "ready",
    sample: jsonSample,
    publicMode: "none",
  },
  {
    id: "n_serve_log",
    folderId: "f_deliver",
    name: "serve.log",
    type: "txt",
    versionId: "v_5",
    blobSha: "sha256:2a9f0e7c1188",
    sizeBytes: 2040,
    updated: "今天 09:12",
    previewStatus: "ready",
    sample: txtSample,
    publicMode: "none",
    updatedBadge: true,
  },
  {
    id: "n_ui",
    folderId: "f_proto",
    name: "查阅页界面稿.png",
    type: "image",
    versionId: "v_4",
    blobSha: "sha256:c40e12aa77b1",
    sizeBytes: 540210,
    updated: "昨天 11:33",
    previewStatus: "ready",
    publicMode: "none",
  },
  {
    id: "n_flow",
    folderId: "f_proto",
    name: "交互流程.png",
    type: "image",
    versionId: "v_2",
    blobSha: "sha256:aa71c3390de2",
    sizeBytes: 331002,
    updated: "昨天 11:31",
    previewStatus: "converting",
    publicMode: "none",
  },
  {
    id: "n_report",
    folderId: "f_data",
    name: "验收数据汇总.xlsx",
    type: "office",
    versionId: "v_2",
    blobSha: "sha256:6b2210ffa0c3",
    sizeBytes: 71220,
    updated: "2 天前",
    previewStatus: "download_only",
    publicMode: "none",
  },
  {
    id: "n_demo",
    folderId: "f_data",
    name: "演示录屏.mp4",
    type: "video",
    versionId: "v_1",
    blobSha: "sha256:fe0091cbaa47",
    sizeBytes: 24880210,
    updated: "2 天前",
    previewStatus: "unsupported",
    publicMode: "none",
  },
  {
    id: "n_susp",
    folderId: "f_archive",
    name: "external-macro.docm",
    type: "office",
    versionId: "v_1",
    blobSha: "sha256:deadbeef0011",
    sizeBytes: 90210,
    updated: "5 天前",
    previewStatus: "unsafe",
    failReason: "文件含可执行宏,ingest 判定为不安全,已阻断预览与常规下载。",
    publicMode: "none",
  },
  {
    id: "n_broken",
    folderId: "f_archive",
    name: "损坏的报告.pdf",
    type: "pdf",
    versionId: "v_1",
    blobSha: "sha256:0f0f0f0f0f0f",
    sizeBytes: 12000,
    updated: "6 天前",
    previewStatus: "failed",
    failReason: "PDF 结构损坏,转换器无法解析页面对象;请重新上传源文件。",
    publicMode: "none",
  },
];

export const TYPE_LABEL: Record<FileNode["type"], string> = {
  pdf: "PDF",
  md: "Markdown",
  txt: "文本",
  json: "JSON",
  csv: "CSV",
  image: "图片",
  video: "视频",
  office: "Office",
};

export const TYPE_TAG: Record<FileNode["type"], string> = {
  pdf: "PDF",
  md: "MD",
  txt: "TXT",
  json: "JSN",
  csv: "CSV",
  image: "IMG",
  video: "VID",
  office: "DOC",
};
