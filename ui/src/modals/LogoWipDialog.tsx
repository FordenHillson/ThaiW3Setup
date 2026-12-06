import { useState } from "react";
import { Check, Copy, ExternalLink, Mail } from "lucide-react";
import logoWipImg from "../assets/logo_wip.jpg";
import { Button, Dialog } from "../design/primitives";
import { openExternalUrl } from "../lib/ipc";

interface Props {
  open: boolean;
  onClose: () => void;
}

const CONTACT_EMAIL = "peerasakt1@gmail.com";
const MAILTO_URL = `mailto:${CONTACT_EMAIL}?subject=${encodeURIComponent(
  "สนใจรับงานทำ Design Title Game ภาษาไทย (ThaiW3Setup)",
)}`;

export function LogoWipDialog({ open, onClose }: Props) {
  const [copied, setCopied] = useState(false);

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(CONTACT_EMAIL);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1600);
    } catch {
      // Clipboard unavailable outside secure origin
    }
  };

  return (
    <Dialog
      open={open}
      onClose={onClose}
      maxWidth="min(540px, calc(100vw - 32px))"
      title="กำลังปรับปรุงโลโก้ภาษาไทยใหม่"
      subtitle="ปิดใช้งานการติดตั้งโลโก้ภาษาไทยชั่วคราว (จะไม่มีการใส่โลโก้ลงในม็อด)"
      footer={
        <Button variant="secondary" onClick={onClose}>
          รับทราบ
        </Button>
      }
    >
      <div className="space-y-4 text-helper text-[var(--ink-secondary)]">
        <div className="overflow-hidden rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-sunken)]">
          <img
            src={logoWipImg}
            alt="ภาพประกอบโต๊ะช่างฝีมือขณะออกแบบโลโก้ภาษาไทยใหม่"
            className="block aspect-video w-full object-cover"
          />
        </div>

        <div className="space-y-2 leading-relaxed">
          <p className="m-0 text-[var(--ink-primary)]">
            ขณะนี้กำลังปรับปรุง logo ใหม่ จึงจะยังไม่มีการใส่โลโก้ภาษาไทยลงในม็อด
            (ข้อความและซับภาษาไทยในเกมยังใช้งานได้ตามปกติ)
          </p>
          <p className="m-0">
            กำลังมองหาผู้รับงานทำ <strong>design Title Game ภาษาไทย</strong> อยู่
            ถ้าสนใจ โปรดติดต่อมาที่
          </p>
        </div>

        <div className="flex flex-wrap items-center justify-between gap-2.5 rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-elevated)] px-3.5 py-2.5">
          <div className="flex items-center gap-2 min-w-0">
            <Mail className="h-4 w-4 shrink-0 text-[var(--accent-primary)]" strokeWidth={1.5} />
            <span className="font-mono text-sm text-[var(--ink-primary)] select-all truncate">
              {CONTACT_EMAIL}
            </span>
          </div>

          <div className="flex items-center gap-1.5 shrink-0">
            <Button size="sm" variant="secondary" onClick={() => void handleCopy()}>
              {copied ? (
                <>
                  <Check className="tw-pop-in h-4 w-4 text-[var(--status-ok)]" strokeWidth={1.5} />
                  คัดลอกแล้ว
                </>
              ) : (
                <>
                  <Copy className="h-4 w-4" strokeWidth={1.5} />
                  คัดลอกอีเมล
                </>
              )}
            </Button>
            <Button size="sm" variant="primary" onClick={() => void openExternalUrl(MAILTO_URL)}>
              <ExternalLink className="h-4 w-4" strokeWidth={1.5} />
              ส่งอีเมล
            </Button>
          </div>
        </div>
      </div>
    </Dialog>
  );
}
