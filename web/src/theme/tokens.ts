// 设计令牌 —— 从《Shelf原型 v1.1.dc.html》精确提取。
// 气质:精密、安静、有秩序;近中性底 + 深青品牌强调色。状态色仅用于徽章与告警。

export const color = {
  // 底与面
  pageBg: "#E9EAE6",
  appBg: "#FBFBF9",
  panel: "#FFFFFF",
  sidebar: "#F7F7F4",
  previewBg: "#F3F4F0",
  listHeaderBg: "#F5F6F1",

  // 深色 chrome(原型控制条 / 深色顶栏)
  chrome: "#161C1A",
  chromeText: "#DCE3DF",
  chromeMuted: "#7E8B85",
  chromeFaint: "#5E6B66",

  // 品牌深青
  brand: "#0E6E66",
  brandHover: "#0B5A53",
  brandTint: "#EAF2F0",
  brandBorder: "#C9DCD7",
  brandText: "#0B5A53",
  brandMeta: "#4E7A72",

  // 文本层级
  ink: "#20251F",
  ink2: "#2A2F29",
  ink3: "#3A403A",
  sub: "#5C635B",
  sub2: "#6B7168",
  muted: "#83887F",
  muted2: "#9AA096",
  faint: "#A2A79F",
  faint2: "#B0B5AC",
  faint3: "#C2C6BD",

  // 分隔线 / 边框
  line: "#E8E7E2",
  line2: "#EFEFEA",
  line3: "#F0F0EB",
  line4: "#ECECE6",
  border: "#E3E4DE",
  border2: "#E2E3DD",
  borderInput: "#DDDED8",

  // 状态
  ok: "#3E7C55",
  warn: "#8A6420",
  warnBg: "#F0EEE4",
  warnBorder: "#E3E0D2",
  warnText: "#7A6F4E",
  danger: "#B3402F",
  dangerSoft: "#C9836F",
  dangerBg: "#FBF0EE",
  dangerBg2: "#FBEFEA",

  // 类型色(文件类型图标 / 角标)
  typePdf: "#B3402F",
  typeDoc: "#2F5FB3",
  typeXls: "#2E7D4F",
  typeImg: "#8A6DB3",
  typeTxt: "#5C635B",
  typeMd: "#0E6E66",
  typeJson: "#8A6420",
  typeVideo: "#B36A2F",
} as const;

export const radius = {
  xs: "5px",
  sm: "6px",
  md: "7px",
  lg: "9px",
  xl: "11px",
  pill: "999px",
} as const;

export const font = {
  sans: "-apple-system,BlinkMacSystemFont,'PingFang SC','Hiragino Sans GB','Microsoft YaHei',sans-serif",
  mono: "ui-monospace,Menlo,'SF Mono',Consolas,monospace",
} as const;

export const shadow = {
  menu: "0 10px 28px rgba(20,24,20,.12)",
  modal: "0 24px 60px rgba(20,24,20,.28)",
  sheet: "0 -8px 30px rgba(20,24,20,.16)",
} as const;

export const MOBILE_BREAKPOINT = 640;
export const TABLET_BREAKPOINT = 1024;
