import { useCallback, useEffect, useRef, useState } from "react";
import { useVirtualizer } from "@tanstack/react-virtual";
import { Check, Copy, ExternalLink, Loader2, RefreshCw, Search, X } from "lucide-react";
import { Badge, Banner, Button, Input, Panel } from "../design/primitives";
import { buildSearchIndex, openExternalUrl, queryTranslations } from "../lib/ipc";
import type { InstallOptions, SearchFilter, SearchPage, SearchRow } from "../lib/types";

interface Props {
  options: InstallOptions;
  gameSupported: boolean;
}

const FILTER_TABS: [SearchFilter, string][] = [
  ["all", "ทั้งหมด"],
  ["translated", "แปลแล้ว"],
  ["untranslated", "ยังไม่แปล"],
  ["overrides", "คำแปลเสริม"],
];

export function SearchScreen({ options, gameSupported }: Props) {
  const [page, setPage] = useState<SearchPage | null>(null);
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<SearchFilter>("all");
  const [loading, setLoading] = useState(false);
  const [searching, setSearching] = useState(false);
  const [statusMsg, setStatusMsg] = useState("");
  const [copiedId, setCopiedId] = useState<number | null>(null);
  const [selectedRow, setSelectedRow] = useState<SearchRow | null>(null);
  const scrollRef = useRef<HTMLDivElement>(null);
  const hasIndexRef = useRef(false);
  const queryReqRef = useRef(0);

  const loadIndex = useCallback(
    async (forceDownload = false) => {
      setLoading(true);
      setStatusMsg("กำลังสร้างดัชนีค้นหาคำแปล...");
      try {
        const res = await buildSearchIndex(options, forceDownload, (ev) => {
          if (ev.message) setStatusMsg(ev.message);
        });
        hasIndexRef.current = true;
        setPage(res);
        setStatusMsg("");
      } catch (err) {
        setStatusMsg(err instanceof Error ? err.message : String(err));
      } finally {
        setLoading(false);
      }
    },
    [options],
  );

  useEffect(() => {
    if (!page && gameSupported) {
      void loadIndex(false);
    }
  }, [gameSupported, loadIndex, page]);

  const runQuery = useCallback((q: string, f: SearchFilter) => {
    const reqId = ++queryReqRef.current;
    setSearching(true);
    queryTranslations(q, f, 0, 5000)
      .then((res) => {
        if (queryReqRef.current === reqId) setPage(res);
      })
      .catch(() => {})
      .finally(() => {
        if (queryReqRef.current === reqId) setSearching(false);
      });
  }, []);

  useEffect(() => {
    if (!hasIndexRef.current) return;
    runQuery(query, filter);
  }, [filter]); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(() => {
    if (!hasIndexRef.current) return;
    setSearching(true);
    const t = window.setTimeout(() => {
      runQuery(query, filter);
    }, 120);
    return () => window.clearTimeout(t);
  }, [query]); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(() => {
    if (!selectedRow) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setSelectedRow(null);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [selectedRow]);

  const rows = page?.rows ?? [];
  const rowVirtualizer = useVirtualizer({
    count: rows.length,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => 88,
    overscan: 12,
  });

  const copyRow = async (id: number, text: string) => {
    try {
      await navigator.clipboard.writeText(`${id}\t${text}`);
      setCopiedId(id);
      window.setTimeout(() => setCopiedId((cur) => (cur === id ? null : cur)), 1400);
    } catch {
      // Clipboard unavailable outside secure origin
    }
  };

  const countForFilter = (f: SearchFilter): number | null => {
    if (!page) return null;
    if (f === "all") return page.total_rows;
    if (f === "translated") return page.translated_rows;
    if (f === "untranslated") return page.untranslated_rows;
    return page.override_rows;
  };

  return (
    <div className="flex h-full min-h-0 w-full flex-col gap-3">
      {!gameSupported && (
        <div className="shrink-0">
          <Banner tone="warn" title="ต้องเลือกโฟลเดอร์เกมก่อนค้นหา">
            ระบบค้นหาอ่านข้อความภาษาอังกฤษจากไฟล์ en.w3strings ในโฟลเดอร์เกมของคุณเทียบกับคำแปลล่าสุด
          </Banner>
        </div>
      )}

      <Panel className="flex min-h-0 flex-1 flex-col">
        <div className="flex min-h-0 flex-1 flex-col gap-3">
          {/* Top Search, Filter & Refresh Controls */}
          <div className="flex flex-wrap items-center justify-between gap-2.5 shrink-0">
            <div className="relative min-w-[240px] flex-1">
              {searching ? (
                <Loader2
                  className="pointer-events-none absolute left-3 top-2.5 h-4 w-4 animate-spin text-[var(--accent-primary)]"
                  strokeWidth={1.5}
                />
              ) : (
                <Search
                  className="pointer-events-none absolute left-3 top-2.5 h-4 w-4 text-[var(--ink-muted)]"
                  strokeWidth={1.5}
                />
              )}
              <Input
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="ค้นหาข้อความไทย / อังกฤษ หรือ String ID"
                className={`pl-9 ${query ? "pr-9" : ""}`}
              />
              {query && (
                <button
                  type="button"
                  aria-label="ล้างคำค้นหา"
                  onClick={() => setQuery("")}
                  className="absolute right-2 top-2 rounded-[var(--radius-tag)] p-1 text-[var(--ink-muted)] hover:bg-[var(--surface-hover)] hover:text-[var(--ink-primary)] cursor-pointer"
                >
                  <X className="h-3.5 w-3.5" strokeWidth={1.5} />
                </button>
              )}
            </div>

            <div className="inline-flex flex-wrap rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-sunken)] p-0.5 text-xs">
              {FILTER_TABS.map(([val, label]) => {
                const cnt = countForFilter(val);
                const active = filter === val;
                return (
                  <button
                    key={val}
                    type="button"
                    onClick={() => setFilter(val)}
                    className={`inline-flex items-center gap-1.5 rounded-[var(--radius-tag)] px-3 py-1.5 transition-colors cursor-pointer ${
                      active
                        ? "bg-[var(--surface-elevated)] font-medium text-[var(--accent-primary)] [box-shadow:var(--highlight-top)]"
                        : "text-[var(--ink-secondary)] hover:text-[var(--ink-primary)]"
                    }`}
                  >
                    <span>{label}</span>
                    {cnt !== null && (
                      <span
                        className={`font-mono text-xs tabular-nums ${
                          active ? "text-[var(--accent-primary)]" : "text-[var(--ink-muted)]"
                        }`}
                      >
                        {cnt.toLocaleString()}
                      </span>
                    )}
                  </button>
                );
              })}
            </div>

            <div className="flex items-center gap-2.5 shrink-0">
              {page && (
                <span className="text-xs text-[var(--ink-muted)] tabular-nums">
                  พบ {page.matching_rows.toLocaleString()} รายการ
                </span>
              )}
              <Button
                size="sm"
                variant="secondary"
                disabled={loading || !gameSupported}
                onClick={() => void loadIndex(true)}
              >
                <RefreshCw
                  className={`h-4 w-4 ${loading ? "animate-spin" : ""}`}
                  strokeWidth={1.5}
                />
                อัปเดตดัชนี
              </Button>
            </div>
          </div>

          {/* Virtualized Table with Sticky Header */}
          <div className="flex min-h-0 flex-1 flex-col overflow-hidden rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-sunken)]">
            <div className="flex shrink-0 items-center gap-3 border-b border-[var(--border-strong)] bg-[var(--surface-panel)] px-3.5 py-2 text-xs font-medium text-[var(--ink-secondary)]">
              <div className="w-40 shrink-0">ID / ต้นทาง</div>
              <div className="min-w-0 flex-1 grid grid-cols-1 sm:grid-cols-2 sm:gap-4">
                <div>ภาษาอังกฤษ</div>
                <div className="hidden sm:block">ภาษาไทย</div>
              </div>
              <div className="w-20 shrink-0 text-right">จัดการ</div>
            </div>

            <div ref={scrollRef} className="min-h-0 flex-1 overflow-y-auto">
              {rows.length === 0 ? (
                <div className="flex h-full items-center justify-center text-helper text-[var(--ink-muted)]">
                  {loading ? statusMsg : "ไม่พบข้อความที่ตรงกับเงื่อนไข"}
                </div>
              ) : (
                <div
                  style={{
                    height: `${rowVirtualizer.getTotalSize()}px`,
                    width: "100%",
                    position: "relative",
                  }}
                >
                  {rowVirtualizer.getVirtualItems().map((vRow) => {
                    const row = rows[vRow.index];
                    const isSelected = selectedRow?.id === row.id;
                    return (
                      <div
                        key={row.id}
                        role="row"
                        aria-selected={isSelected}
                        onClick={() => setSelectedRow((cur) => (cur?.id === row.id ? null : row))}
                        style={{
                          position: "absolute",
                          top: 0,
                          left: 0,
                          width: "100%",
                          height: `${vRow.size}px`,
                          transform: `translateY(${vRow.start}px)`,
                        }}
                        className={`flex items-center gap-3 border-b border-[var(--border-subtle)] px-3.5 py-2 transition-colors cursor-pointer ${
                          isSelected
                            ? "border-l-2 border-l-[var(--accent-primary)] bg-[var(--accent-tint)]"
                            : "hover:bg-[var(--surface-panel)]"
                        }`}
                      >
                        <div className="w-48 shrink-0 space-y-1">
                          <div className="flex items-center gap-1.5">
                            <span className="font-mono text-xs text-[var(--ink-primary)] tabular-nums">
                              {row.id}
                            </span>
                            {row.has_override && <Badge tone="accent">เสริม</Badge>}
                            {row.keep_english && <Badge tone="neutral">คงอังกฤษ</Badge>}
                            {!row.is_translated && !row.keep_english && (
                              <Badge tone="warn">ยังไม่แปล</Badge>
                            )}
                          </div>
                          {row.sheet_label && (
                            <div className="truncate font-mono text-xs text-[var(--ink-muted)]">
                              {row.sheet_label}
                              {row.cell_ref ? ` · ${row.cell_ref}` : ""}
                            </div>
                          )}
                        </div>

                        <div className="min-w-0 flex-1 grid grid-cols-1 gap-0.5 sm:grid-cols-2 sm:gap-4 text-helper">
                          <div className="truncate text-[var(--ink-secondary)]" title={row.en}>
                            {row.en || "—"}
                          </div>
                          <div
                            className={`truncate ${
                              row.th ? "text-[var(--ink-primary)]" : "text-[var(--ink-muted)]"
                            }`}
                            title={row.th || "ยังไม่มีคำแปล"}
                          >
                            {row.th || "ยังไม่มีคำแปล"}
                          </div>
                        </div>

                        <div className="flex w-20 shrink-0 items-center justify-end gap-1">
                          {row.sheet_url && (
                            <Button
                              size="sm"
                              variant="ghost"
                              onClick={(e) => {
                                e.stopPropagation();
                                void openExternalUrl(row.sheet_url!);
                              }}
                              title={`เปิดเซลล์ ${row.sheet_label ?? "Google Sheet"}${
                                row.cell_ref ? ` (${row.cell_ref})` : ""
                              } ใน Google Sheet`}
                              aria-label={`เปิดเซลล์ ${row.id} ใน Google Sheet`}
                              className="px-2"
                            >
                              <ExternalLink
                                className="h-4 w-4 text-[var(--accent-primary)]"
                                strokeWidth={1.5}
                              />
                            </Button>
                          )}
                          <Button
                            size="sm"
                            variant="ghost"
                            onClick={(e) => {
                              e.stopPropagation();
                              void copyRow(row.id, row.th || row.en);
                            }}
                            title="คัดลอก ID และข้อความ"
                            aria-label={`คัดลอก ID ${row.id} และข้อความ`}
                            className="px-2"
                          >
                            {copiedId === row.id ? (
                              <Check
                                className="tw-pop-in h-4 w-4 text-[var(--status-ok)]"
                                strokeWidth={1.5}
                              />
                            ) : (
                              <Copy className="h-4 w-4" strokeWidth={1.5} />
                            )}
                          </Button>
                        </div>
                      </div>
                    );
                  })}
                </div>
              )}
            </div>
          </div>

          {page && page.matching_rows > rows.length && (
            <div className="shrink-0 text-xs text-[var(--ink-muted)] tabular-nums">
              แสดง {rows.length.toLocaleString()} รายการแรกจากทั้งหมด{" "}
              {page.matching_rows.toLocaleString()} รายการที่ตรงกัน (พิมพ์เพิ่มเพื่อกรองให้แคบลง)
            </div>
          )}
        </div>
      </Panel>

      {/* Contextual Selected Row Detail Panel */}
      {selectedRow && (
        <Panel className="tw-slide-up shrink-0">
          <div className="space-y-3">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="flex flex-wrap items-center gap-2 text-xs">
                <span className="font-mono font-medium text-[var(--ink-primary)] tabular-nums">
                  ID {selectedRow.id} ({selectedRow.id_hex})
                </span>
                {selectedRow.sheet_label && (
                  <Badge tone="neutral">
                    {selectedRow.sheet_label}
                    {selectedRow.cell_ref ? ` · ${selectedRow.cell_ref}` : ""}
                  </Badge>
                )}
                {selectedRow.has_override && <Badge tone="accent">คำแปลเสริม</Badge>}
                {selectedRow.keep_english && <Badge tone="neutral">คงภาษาอังกฤษ</Badge>}
                {!selectedRow.is_translated && !selectedRow.keep_english && (
                  <Badge tone="warn">ยังไม่แปล</Badge>
                )}
              </div>

              <div className="flex items-center gap-2">
                {selectedRow.sheet_url && (
                  <Button
                    size="sm"
                    variant="primary"
                    onClick={() => void openExternalUrl(selectedRow.sheet_url!)}
                  >
                    <ExternalLink className="h-4 w-4" strokeWidth={1.5} />
                    เปิดเซลล์ใน Google Sheet
                  </Button>
                )}
                <Button
                  size="sm"
                  variant="secondary"
                  onClick={() => void copyRow(selectedRow.id, selectedRow.th || selectedRow.en)}
                >
                  {copiedId === selectedRow.id ? (
                    <>
                      <Check className="tw-pop-in h-4 w-4 text-[var(--status-ok)]" strokeWidth={1.5} />
                      คัดลอกแล้ว
                    </>
                  ) : (
                    <>
                      <Copy className="h-4 w-4" strokeWidth={1.5} />
                      คัดลอก ID + ข้อความ
                    </>
                  )}
                </Button>
                <button
                  type="button"
                  aria-label="ปิดรายละเอียดข้อความ"
                  onClick={() => setSelectedRow(null)}
                  className="rounded-[var(--radius-control)] p-1.5 text-[var(--ink-muted)] hover:bg-[var(--surface-elevated)] hover:text-[var(--ink-primary)] cursor-pointer"
                >
                  <X className="h-4 w-4" strokeWidth={1.5} />
                </button>
              </div>
            </div>

            <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
              <div className="rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-sunken)] p-3">
                <div className="mb-1 text-xs font-medium text-[var(--ink-muted)]">ภาษาอังกฤษ</div>
                <div className="max-h-24 overflow-y-auto text-helper leading-relaxed text-[var(--ink-secondary)] whitespace-pre-wrap break-words">
                  {selectedRow.en || "—"}
                </div>
              </div>
              <div className="rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-sunken)] p-3">
                <div className="mb-1 text-xs font-medium text-[var(--ink-muted)]">ภาษาไทย</div>
                <div
                  className={`max-h-24 overflow-y-auto text-helper leading-relaxed whitespace-pre-wrap break-words ${
                    selectedRow.th ? "text-[var(--ink-primary)]" : "text-[var(--ink-muted)]"
                  }`}
                >
                  {selectedRow.th || "ยังไม่มีคำแปล"}
                </div>
              </div>
            </div>
          </div>
        </Panel>
      )}
    </div>
  );
}
