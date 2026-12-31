import { Square } from "lucide-react";
import { Button, ProgressBar } from "../design/primitives";

interface OperationFooterBarProps {
  progress: number;
  statusMessage: string;
  onCancel: () => void;
}

export function OperationFooterBar({
  progress,
  statusMessage,
  onCancel,
}: OperationFooterBarProps) {
  return (
    <footer className="tw-slide-up shrink-0 border-t border-[var(--border-subtle)] bg-[var(--surface-panel)] px-6 py-3">
      <div className="space-y-2">
        <ProgressBar value={progress} active />
        <div className="flex items-center justify-between gap-3">
          <div className="flex min-w-0 items-center gap-2.5">
            <span className="shrink-0 font-mono text-xs font-medium text-[var(--accent-primary)] tabular-nums">
              {Math.round(Math.max(0, Math.min(1, progress)) * 100)}%
            </span>
            <span
              key={statusMessage}
              className="tw-screen-enter truncate text-helper text-[var(--ink-secondary)]"
              title={statusMessage}
            >
              {statusMessage || "กำลังดำเนินการ..."}
            </span>
          </div>
          <Button size="sm" variant="danger" onClick={onCancel}>
            <Square className="h-4 w-4" strokeWidth={1.5} />
            ยกเลิก
          </Button>
        </div>
      </div>
    </footer>
  );
}
