import { useMemo, useState } from "react";
import Markdown from "react-markdown";
import remarkGfm from "remark-gfm";
import { openExternalUrl } from "../lib/ipc";

interface MarkdownNotesProps {
  content: string;
}

const SAFE_HTTPS_PREFIX = /^https:\/\//i;

/**
 * Validate URLs strictly to https:// so untrusted release notes cannot inject
 * javascript:, data:, or file: schemes.
 */
export function isSafeHttpsUrl(url: string | undefined | null): url is string {
  if (!url) return false;
  return SAFE_HTTPS_PREFIX.test(url.trim());
}

/**
 * GitHub Release notes often contain HTML `<img ...>` tags generated when
 * dragging images into the release editor. Convert safe `https://` `<img ...>`
 * tags into standard Markdown images so react-markdown renders them cleanly
 * without enabling raw HTML or dangerouslySetInnerHTML.
 */
export function normalizeGitHubReleaseMarkdown(raw: string): string {
  if (!raw) return "";
  return raw.replace(/<img\b[^>]*>/gi, (tag) => {
    const srcMatch = tag.match(/\bsrc\s*=\s*(?:"([^"]*)"|'([^']*)')/i);
    const altMatch = tag.match(/\balt\s*=\s*(?:"([^"]*)"|'([^']*)')/i);
    const src = (srcMatch?.[1] ?? srcMatch?.[2] ?? "").trim();
    if (!isSafeHttpsUrl(src)) return "";
    const alt = (altMatch?.[1] ?? altMatch?.[2] ?? "")
      .replace(/[\r\n]+/g, " ")
      .replace(/[\[\]]/g, "")
      .trim();
    return `\n\n![${alt}](${src})\n\n`;
  });
}

function SafeMarkdownImage({ src, alt }: { src?: string; alt?: string }) {
  const [failed, setFailed] = useState(false);

  if (!isSafeHttpsUrl(src)) return null;

  if (failed) {
    return alt ? (
      <div className="my-3 rounded-[var(--radius-control)] border border-[var(--border-subtle)] bg-[var(--surface-elevated)] px-3 py-2 text-xs text-[var(--ink-muted)]">
        {alt}
      </div>
    ) : null;
  }

  return (
    <figure className="my-3 overflow-hidden rounded-[var(--radius-control)] border border-[var(--border-strong)] bg-[var(--surface-sunken)]">
      <img
        src={src}
        alt={alt ?? ""}
        loading="lazy"
        referrerPolicy="no-referrer"
        onError={() => setFailed(true)}
        className="block max-h-[320px] w-full object-contain bg-[var(--surface-sunken)]"
      />
      {alt && (
        <figcaption className="border-t border-[var(--border-subtle)] px-3 py-1.5 text-xs text-[var(--ink-muted)]">
          {alt}
        </figcaption>
      )}
    </figure>
  );
}

export function MarkdownNotes({ content }: MarkdownNotesProps) {
  const normalized = useMemo(() => normalizeGitHubReleaseMarkdown(content), [content]);

  if (!normalized.trim()) {
    return (
      <p className="m-0 text-helper text-[var(--ink-muted)]">ไม่มีรายละเอียดเพิ่มเติม</p>
    );
  }

  return (
    <div className="tw-md-prose">
      <Markdown
        remarkPlugins={[remarkGfm]}
        urlTransform={(url) => (isSafeHttpsUrl(url) ? url : "")}
        components={{
          p: ({ node, children }) => {
            const hasImage = Boolean(
              node?.children?.some(
                (child) => child.type === "element" && child.tagName === "img",
              ),
            );
            return hasImage ? <div className="my-2">{children}</div> : <p>{children}</p>;
          },
          a: ({ href, children }) => {
            if (!isSafeHttpsUrl(href)) {
              return <span>{children}</span>;
            }
            return (
              <button
                type="button"
                onClick={() => void openExternalUrl(href)}
                className="inline text-left text-[var(--accent-primary)] underline decoration-[var(--accent-primary)]/45 underline-offset-2 transition-colors hover:text-[var(--accent-hover)] cursor-pointer"
              >
                {children}
              </button>
            );
          },
          img: ({ src, alt }) => <SafeMarkdownImage src={src} alt={alt} />,
        }}
      >
        {normalized}
      </Markdown>
    </div>
  );
}
