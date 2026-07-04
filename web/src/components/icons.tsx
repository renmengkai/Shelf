import { color } from "../theme/tokens";
import type { NormalizedType } from "../mock/types";
import { TYPE_TAG } from "../mock/data";

type P = { size?: number; c?: string };

export function FolderIcon({ size = 15, c = "#8A9088", fill = "#F1F2ED" }: P & { fill?: string }) {
  return (
    <svg width={size} height={(size * 13) / 15} viewBox="0 0 15 13" fill="none" style={{ flex: "none" }}>
      <path
        d="M1 2.8C1 2.1 1.6 1.5 2.3 1.5H5.4L6.9 3.2H12.7C13.4 3.2 14 3.8 14 4.5V10.2C14 10.9 13.4 11.5 12.7 11.5H2.3C1.6 11.5 1 10.9 1 10.2V2.8Z"
        stroke={c}
        strokeWidth="1.2"
        fill={fill}
      />
    </svg>
  );
}

const TYPE_COLOR: Record<NormalizedType, string> = {
  pdf: color.typePdf,
  doc: color.typeDoc,
  md: color.typeMd,
  txt: color.typeTxt,
  json: color.typeJson,
  csv: color.typeXls,
  image: color.typeImg,
  video: color.typeVideo,
  office: color.typeDoc,
} as unknown as Record<NormalizedType, string>;

export function typeColor(t: NormalizedType) {
  return TYPE_COLOR[t] ?? color.typeTxt;
}

export function FileIcon({ type, size = 19 }: { type: NormalizedType; size?: number }) {
  const c = typeColor(type);
  return (
    <svg width={size} height={size} viewBox="0 0 20 20" fill="none" style={{ flex: "none" }}>
      <path
        d="M4.5 3.2C4.5 2.5 5.1 2 5.8 2H11.8L15.5 5.7V16.8C15.5 17.5 14.9 18 14.2 18H5.8C5.1 18 4.5 17.5 4.5 16.8V3.2Z"
        stroke={c}
        strokeWidth="1.2"
        fill="#FFFFFF"
      />
      <path d="M11.8 2V5.7H15.5" stroke={c} strokeWidth="1.1" />
      <text x="10" y="15" textAnchor="middle" fontSize="5.2" fontWeight="700" fill={c} fontFamily="ui-monospace,Menlo,monospace">
        {TYPE_TAG[type]}
      </text>
    </svg>
  );
}

export function DownloadIcon({ size = 12, c = "#6B7168" }: P) {
  return (
    <svg width={size} height={size} viewBox="0 0 12 12" fill="none">
      <path d="M6 1.5V8M6 8L3.2 5.2M6 8L8.8 5.2" stroke={c} strokeWidth="1.3" strokeLinecap="round" strokeLinejoin="round" />
      <path d="M1.5 10.5H10.5" stroke={c} strokeWidth="1.3" strokeLinecap="round" />
    </svg>
  );
}

export function CopyIcon({ size = 12, c = "#6B7168" }: P) {
  return (
    <svg width={size} height={size} viewBox="0 0 12 12" fill="none">
      <rect x="3.5" y="3.5" width="7" height="7" rx="1.5" stroke={c} strokeWidth="1.2" />
      <path d="M8.5 3.5V2.5C8.5 1.7 7.8 1 7 1H2.5C1.7 1 1 1.7 1 2.5V7C1 7.8 1.7 8.5 2.5 8.5H3.5" stroke={c} strokeWidth="1.2" />
    </svg>
  );
}

export function GlobeIcon({ size = 13, c = "#6B7168" }: P) {
  return (
    <svg width={size} height={size} viewBox="0 0 14 14" fill="none">
      <circle cx="7" cy="7" r="5.6" stroke={c} strokeWidth="1.2" />
      <path d="M1.4 7H12.6M7 1.4C5 3.4 5 10.6 7 12.6C9 10.6 9 3.4 7 1.4Z" stroke={c} strokeWidth="1" />
    </svg>
  );
}

export function ChevronIcon({ size = 7, c = "#9AA096" }: P) {
  return (
    <svg width={size} height={(size * 10) / 7} viewBox="0 0 7 10" fill="none">
      <path d="M1.5 1L5.5 5L1.5 9" stroke={c} strokeWidth="1.4" strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  );
}

export function SearchIcon({ size = 13, c = "#9AA096" }: P) {
  return (
    <svg width={size} height={size} viewBox="0 0 13 13" fill="none">
      <circle cx="5.6" cy="5.6" r="4.1" stroke={c} strokeWidth="1.3" />
      <line x1="8.9" y1="8.9" x2="12" y2="12" stroke={c} strokeWidth="1.3" strokeLinecap="round" />
    </svg>
  );
}

export function UploadIcon({ size = 12, c = "#fff" }: P) {
  return (
    <svg width={size} height={size} viewBox="0 0 12 12" fill="none">
      <path d="M6 8.5V1.5M6 1.5L3 4.5M6 1.5L9 4.5" stroke={c} strokeWidth="1.4" strokeLinecap="round" strokeLinejoin="round" />
      <path d="M1.5 8.5V10.5H10.5V8.5" stroke={c} strokeWidth="1.4" strokeLinecap="round" />
    </svg>
  );
}

export function WarnTriangle({ size = 22, c = "#B3402F" }: P) {
  return (
    <svg width={size} height={(size * 20) / 22} viewBox="0 0 22 20" fill="none">
      <path d="M11 1.5L21 18.5H1L11 1.5Z" stroke={c} strokeWidth="1.6" strokeLinejoin="round" />
      <path d="M11 8V12.5" stroke={c} strokeWidth="1.8" strokeLinecap="round" />
      <circle cx="11" cy="15.5" r="1.3" fill={c} />
    </svg>
  );
}

export function ErrorCircle({ size = 34, c = "#C9836F" }: P) {
  return (
    <svg width={size} height={size} viewBox="0 0 34 34" fill="none">
      <circle cx="17" cy="17" r="14" stroke={c} strokeWidth="1.6" />
      <path d="M17 10V18" stroke={c} strokeWidth="1.8" strokeLinecap="round" />
      <circle cx="17" cy="23" r="1.4" fill={c} />
    </svg>
  );
}

export function LockIcon({ size = 34, c = "#9AA096" }: P) {
  return (
    <svg width={size} height={size} viewBox="0 0 34 34" fill="none">
      <rect x="8" y="15" width="18" height="13" rx="3" stroke={c} strokeWidth="1.6" />
      <path d="M12 15V11.5C12 8.5 14.2 6 17 6C19.8 6 22 8.5 22 11.5V15" stroke={c} strokeWidth="1.6" />
      <circle cx="17" cy="21.5" r="1.8" fill={c} />
    </svg>
  );
}
