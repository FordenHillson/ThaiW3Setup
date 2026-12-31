import { useState } from "react";
import { Download, ExternalLink, RefreshCw } from "lucide-react";
import { MarkdownNotes } from "../components/MarkdownNotes";
import { Banner, Button, Dialog, ProgressBar } from "../design/primitives";
import { installAppUpdate, openExternalUrl } from "../lib/ipc";
import type { AppInfo, UpdateCheckInfo } from "../lib/types";

const RELEASES_URL = "https://github.com/FordenHillson/ThaiW3Setup/releases";

interface Props {
  open: boolean;
  onClose: () => void;
  updateInfo: UpdateCheckInfo | null;
  appInfo: AppInfo | null;
  checking: boolean;
  error: string | null;
  onCheckAgain: () => void;
}

export function UpdateDialog({
  open,
  onClose,
  updateInfo,
  appInfo,
  checking,
  error,
  onCheckAgain,
}: Props) {
  const [updating, setUpdating] = useState(false);
  const [progress, setProgress] = useState(0);
  const [msg, setMsg] = useState("");
  const [err, setErr] = useState("");

  const rel = updateInfo?.release;
  const dlLower = rel?.download_url.toLowerCase() ?? "";
  const isInstallerDownload = Boolean(
    rel && !updateInfo?.isMacos && !updateInfo?.isPortable && dlLower.endsWith(".exe"),
  );
  const isZipDownload = Boolean(rel && dlLower.endsWith(".zip"));

  const downloadLabel = isInstallerDownload
    ? "ดาวน์โหลดตัวติดตั้ง (.exe)"
    : isZipDownload
    ? "ดาวน์โหลด (.zip)"
    : "เปิดหน้าดาวน์โหลด";

  const handleInAppUpdate = async () => {
    setUpdating(true);
    setErr("");
    setMsg("กำลังดาวน์โหลดอัปเดต...");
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
      onClose={updating ? () => {} : onClose}
      dismissOnBackdrop={!updating}
      maxWidth={rel ? "min(760px, calc(100vw - 32px))" : undefined}
      title={rel ? `ThaiW3Setup v${rel.version}` : "อัปเดตโปรแกรม"}
      subtitle={
        rel
          ? `v${updateInfo?.currentVersion} → v${rel.version}`
          : undefined
      }
      footer={
        rel ? (
          <div className="flex w-full flex-wrap items-center justify-between gap-2">
            <Button variant="ghost" onClick={onClose} disabled={updating}>
              ไว้ทีหลัง
            </Button>
            <div className="flex flex-wrap items-center gap-2">
              <Button
                variant={updateInfo?.canInAppUpdate ? "secondary" : "primary"}
                disabled={updating}
                onClick={() => void openExternalUrl(rel.download_url)}
              >
                <Download className="h-4 w-4" strokeWidth={1.5} />
                {downloadLabel}
              </Button>
              {updateInfo?.canInAppUpdate && (
                <Button variant="primary" disabled={updating} onClick={() => void handleInAppUpdate()}>
                  <RefreshCw
                    className={`h-4 w-4 ${updating ? "animate-spin" : ""}`}
                    strokeWidth={1.5}
                  />
                  {updating ? "กำลังอัปเดต..." : "อัปเดตเลย"}
                </Button>
              )}
            </div>
          </div>
        ) : (
          <>
            <Button variant="secondary" onClick={onClose} disabled={updating}>
              ปิด
            </Button>
            {!checking && error && (
              <Button variant="secondary" onClick={() => void openExternalUrl(RELEASES_URL)}>
                <ExternalLink className="h-4 w-4" strokeWidth={1.5} />
                เปิดหน้า Releases
              </Button>
            )}
            <Button variant="primary" disabled={checking} onClick={onCheckAgain}>
              <RefreshCw
                className={`h-4 w-4 ${checking ? "animate-spin" : ""}`}
                strokeWidth={1.5}
              />
              {checking ? "กำลังตรวจสอบ..." : "ตรวจสอบอีกครั้ง"}
            </Button>
          </>
        )
      }
    >
      {!rel ? (
        checking ? (
          <Banner tone="neutral" title="กำลังตรวจสอบอัปเดต...">
            <span className="inline-flex items-center gap-2">
              <RefreshCw className="h-3.5 w-3.5 animate-spin shrink-0" strokeWidth={1.5} />
              กำลังตรวจสอบเวอร์ชันล่าสุดจาก GitHub...
            </span>
          </Banner>
        ) : error ? (
          <Banner tone="warn" title="ตรวจสอบอัปเดตไม่สำเร็จ">
            {error}
          </Banner>
        ) : updateInfo !== null ? (
          <Banner tone="ok" title="โปรแกรมเป็นเวอร์ชันล่าสุดแล้ว">
            คุณกำลังใช้งาน ThaiW3Setup v{updateInfo.currentVersion || appInfo?.version}
          </Banner>
        ) : (
          <Banner tone="neutral" title="ยังไม่ได้ตรวจสอบอัปเดต">
            กดตรวจสอบอีกครั้งเพื่อเช็คเวอร์ชันล่าสุดจาก GitHub
          </Banner>
        )
      ) : (
        <div className="space-y-4">
          <div className="max-h-[380px] overflow-y-auto rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-canvas)] px-4 py-3.5">
            <MarkdownNotes content={rel.notes} />
          </div>

          {updating && (
            <div className="space-y-1.5">
              <ProgressBar value={progress} active />
              <div className="flex items-center justify-between gap-2 text-xs text-[var(--ink-secondary)]">
                <span className="truncate">{msg}</span>
                <span className="font-mono text-[var(--accent-primary)] tabular-nums">
                  {Math.round(Math.max(0, Math.min(1, progress)) * 100)}%
                </span>
              </div>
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
