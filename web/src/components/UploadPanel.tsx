import { useEffect, useRef } from "react";
import { Modal } from "./Modal";
import { useStore } from "../store/store";
import { color, radius } from "../theme/tokens";

export function UploadPanel() {
  const { s, d } = useStore();
  const open = s.upload.open;
  const stage = s.upload.stage;
  const fileRef = useRef<HTMLInputElement>(null);

  // mock 演示:模拟上传 → 转换 → 完成流转;live 由效果层按真实请求推进
  useEffect(() => {
    if (!open || s.live) return;
    if (stage === "loading") {
      const id = setTimeout(() => d({ t: "uploadStage", v: "converting" }), 900);
      return () => clearTimeout(id);
    }
    if (stage === "converting") {
      const id = setTimeout(() => d({ t: "uploadStage", v: "done" }), 1100);
      return () => clearTimeout(id);
    }
  }, [open, stage, s.live, d]);

  if (!open) return null;

  const pickFile = (f: File | undefined | null) => {
    if (f) d({ t: "uploadFile", file: f });
  };

  return (
    <Modal onClose={() => d({ t: "closeUpload" })} width={460} labelledBy="up-title">
      <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
        <div id="up-title" style={{ fontSize: 15, fontWeight: 650 }}>
          {s.uploadReplaceId ? "替换内容(生成新版本)" : "上传文件"}
        </div>
        <span style={{ flex: 1 }} />
        <button
          onClick={() => d({ t: "closeUpload" })}
          style={{ border: "none", background: "transparent", color: color.sub2, fontSize: 15 }}
        >
          ✕
        </button>
      </div>

      {stage === "idle" && (
        <>
          {s.live && (
            <input
              ref={fileRef}
              type="file"
              style={{ display: "none" }}
              onChange={(e) => {
                pickFile(e.target.files?.[0]);
                e.target.value = "";
              }}
            />
          )}
          {s.uploadError && (
            <div style={{ marginTop: 10, padding: "8px 12px", borderRadius: radius.md, background: "#FBEFEA", border: "1px solid #F0D6CE", fontSize: 11.5, color: "#B3402F", lineHeight: 1.6 }}>
              {s.uploadError}
            </div>
          )}
          <div
            onClick={() => (s.live ? fileRef.current?.click() : d({ t: "uploadStage", v: "loading" }))}
            onDragOver={(e) => e.preventDefault()}
            onDrop={(e) => {
              if (!s.live) return;
              e.preventDefault();
              pickFile(e.dataTransfer.files?.[0]);
            }}
            style={{
              marginTop: 14,
              height: 150,
              border: `1.5px dashed ${color.brandBorder}`,
              borderRadius: radius.lg,
              background: color.brandTint,
              display: "flex",
              flexDirection: "column",
              alignItems: "center",
              justifyContent: "center",
              gap: 8,
              cursor: "pointer",
            }}
          >
            <svg width="30" height="30" viewBox="0 0 30 30" fill="none">
              <path d="M15 20V7M15 7L10 12M15 7L20 12" stroke={color.brand} strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" />
              <path d="M6 22V25H24V22" stroke={color.brand} strokeWidth="1.6" strokeLinecap="round" />
            </svg>
            <div style={{ fontSize: 13, color: color.brandText, fontWeight: 500 }}>拖拽文件到此,或点击选择</div>
            <div style={{ fontSize: 11, color: color.muted }}>自动校验文件真实类型 · 单文件与总量有上限</div>
          </div>
        </>
      )}

      {stage === "loading" && <Progress label="上传中…" pct={62} />}
      {stage === "converting" && <Progress label="生成预览中(隔离 · 禁网 · 限时)…" pct={100} spin />}

      {stage === "done" && (
        <div
          style={{
            marginTop: 14,
            display: "flex",
            flexDirection: "column",
            alignItems: "center",
            gap: 10,
            padding: "20px 0",
          }}
        >
          <div
            style={{
              width: 40,
              height: 40,
              borderRadius: "50%",
              background: color.brandTint,
              display: "flex",
              alignItems: "center",
              justifyContent: "center",
            }}
          >
            <svg width="18" height="18" viewBox="0 0 18 18" fill="none">
              <path d="M4 9.5L7.5 13L14 5.5" stroke={color.brand} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" />
            </svg>
          </div>
          <div style={{ fontSize: 13.5, fontWeight: 600 }}>已上传并进入预览生成队列</div>
          <div style={{ fontSize: 11.5, color: color.muted }}>预览生成完成后即可在线查看</div>
          <button
            onClick={() => d({ t: "closeUpload" })}
            style={{
              marginTop: 4,
              height: 32,
              padding: "0 18px",
              borderRadius: radius.md,
              border: "none",
              background: color.brand,
              color: "#fff",
              fontSize: 12.5,
            }}
          >
            完成
          </button>
        </div>
      )}
    </Modal>
  );
}

function Progress({ label, pct, spin }: { label: string; pct: number; spin?: boolean }) {
  return (
    <div style={{ marginTop: 18, display: "flex", flexDirection: "column", gap: 12, padding: "8px 0 12px" }}>
      <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
        {spin && (
          <div
            style={{
              width: 18,
              height: 18,
              borderRadius: "50%",
              border: "2.4px solid #DCDED7",
              borderTopColor: color.brand,
              animation: "spin .9s linear infinite",
              flex: "none",
            }}
          />
        )}
        <span style={{ fontSize: 12.5, color: color.ink3 }}>{label}</span>
      </div>
      <div style={{ height: 6, borderRadius: 4, background: "#EDEEE8", overflow: "hidden" }}>
        <div
          style={{
            width: `${pct}%`,
            height: "100%",
            background: color.brand,
            transition: "width .4s ease",
          }}
        />
      </div>
    </div>
  );
}
