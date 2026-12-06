import { useState } from "react";
import { Download, RefreshCw } from "lucide-react";
import { Banner, Button, Dialog, ProgressBar } from "../design/primitives";
import { installAppUpdate, openExternalUrl } from "../lib/ipc";
import type { AppInfo, UpdateCheckInfo } from "../lib/types";

interface Props {
  open: boolean;
  onClose: () => void;
  updateInfo: UpdateCheckInfo | null;
  appInfo: AppInfo | null;
}

export function UpdateDialog({ open, onClose, updateInfo, appInfo }: Props) {
  const [updating, setUpdating] = useState(false);
  const [progress, setProgress] = useState(0);
  const [msg, setMsg] = useState("");
  const [err, setErr] = useState("");

  const rel = updateInfo?.release;

  const handleInAppUpdate = async () => {
    setUpdating(true);
    setErr("");
    setMsg("กำลังตรวจสอบและดาวน์โหลดอัปเดต...");
    try {
      await installAppUpdate((ev) => {
        setProgress(ev.fraction);
        if (ev.message) setMsg(ev.message);
      });
    } catch (e) {
      setErr(e instanceof Error ? e.message : String(e));
      setUpdating(false);
    }
  };

  return (
    <Dialog
      open={open}
      onClose={onClose}
      title={rel ? `เวอร์ชันใหม่ v${rel.version}` : "อัปเดตโปรแกรม"}
      subtitle={
        rel
          ? `เวอร์ชันปัจจุบัน v${updateInfo?.currentVersion}`
          : "ตรวจสอบการอัปเดต ThaiW3Setup"
      }
      footer={
        <>
          <Button variant="secondary" onClick={onClose} disabled={updating}>
            ปิด
          </Button>
          {rel && (
            <Button
              variant={updateInfo?.canInAppUpdate ? "secondary" : "primary"}
              disabled={updating}
              onClick={() => void openExternalUrl(rel.download_url)}
            >
              <Download className="h-4 w-4" strokeWidth={1.5} />
              ดาวน์โหลด (.zip)
            </Button>
          )}
          {rel && updateInfo?.canInAppUpdate && (
            <Button variant="primary" disabled={updating} onClick={() => void handleInAppUpdate()}>
              <RefreshCw
                className={`h-4 w-4 ${updating ? "animate-spin" : ""}`}
                strokeWidth={1.5}
              />
              อัปเดตอัตโนมัติในแอป
            </Button>
          )}
        </>
      }
    >
      {!rel ? (
        <Banner tone="ok" title="โปรแกรมเป็นเวอร์ชันล่าสุดแล้ว">
          คุณกำลังใช้งาน ThaiW3Setup v{appInfo?.version}
        </Banner>
      ) : (
        <div className="space-y-3.5">
          <div className="max-h-56 overflow-y-auto rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-sunken)] p-3.5 text-[13px] leading-relaxed whitespace-pre-wrap text-[var(--ink-secondary)]">
            {rel.notes || "ไม่มีรายละเอียดเพิ่มเติม"}
          </div>

          <p className="m-0 text-xs leading-relaxed text-[var(--ink-muted)]">
            วิธีอัปเดต: ค่าที่ตั้งไว้ทั้งหมดถูกเก็บแยกไว้ใน {appInfo?.dataDir} จึงไม่สูญหาย{" "}
            {updateInfo?.canInAppUpdate
              ? "กดปุ่มอัปเดตอัตโนมัติหรือดาวน์โหลดไฟล์ติดตั้งใหม่ได้ทันที"
              : "ดาวน์โหลดไฟล์ zip แล้วแตกทับโฟลเดอร์เดิม (หรือแทนที่แอปใน Applications บน macOS)"}
          </p>

          {updating && (
            <div className="space-y-1.5">
              <ProgressBar value={progress} />
              <div className="text-[13px] text-[var(--ink-secondary)]">{msg}</div>
            </div>
          )}

          {err && (
            <Banner tone="bad" title="อัปเดตอัตโนมัติไม่สำเร็จ">
              {err}
            </Banner>
          )}
        </div>
      )}
    </Dialog>
  );
}
