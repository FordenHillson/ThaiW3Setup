import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as ipc from "../lib/ipc";
import {
  isSafeHttpsUrl,
  MarkdownNotes,
  normalizeGitHubReleaseMarkdown,
} from "./MarkdownNotes";

afterEach(() => {
  vi.restoreAllMocks();
  cleanup();
});

describe("MarkdownNotes", () => {
  it("validates https-only URLs and rejects unsafe schemes", () => {
    expect(isSafeHttpsUrl("https://github.com/user-attachments/assets/123")).toBe(true);
    expect(isSafeHttpsUrl("http://example.com/img.png")).toBe(false);
    expect(isSafeHttpsUrl("javascript:alert(1)")).toBe(false);
    expect(isSafeHttpsUrl("data:image/svg+xml,<svg/>")).toBe(false);
  });

  it("converts safe GitHub HTML <img> tags to markdown images and drops unsafe ones", () => {
    const raw = [
      '### อัปเดตใหม่',
      '<img width="1280" alt="ตัวอย่างหน้าจอ" src="https://github.com/user-attachments/assets/abc.png" />',
      '<img alt="bad" src="javascript:alert(1)" />',
    ].join("\n");

    const normalized = normalizeGitHubReleaseMarkdown(raw);
    expect(normalized).toContain("![ตัวอย่างหน้าจอ](https://github.com/user-attachments/assets/abc.png)");
    expect(normalized).not.toContain("javascript:");
  });

  it("renders headings, lists, tables, safe images, and opens links via openExternalUrl", () => {
    const openSpy = vi.spyOn(ipc, "openExternalUrl").mockResolvedValue(undefined);
    const md = [
      "### สิ่งใหม่ในเวอร์ชันนี้",
      "- **โหมดตั้งค่าแบบง่าย** พร้อมสร้าง `.zip`",
      "",
      "| หมวด | รายละเอียด |",
      "| --- | --- |",
      "| HUD | ปรับตำแหน่งง่ายขึ้น |",
      "",
      '<img alt="ภาพประกอบ" src="https://example.com/shot.png" />',
      "",
      "ดูเพิ่มเติมที่ [หน้า GitHub](https://github.com/FordenHillson/ThaiW3Setup)",
    ].join("\n");

    render(<MarkdownNotes content={md} />);

    expect(screen.getByRole("heading", { name: "สิ่งใหม่ในเวอร์ชันนี้" })).toBeTruthy();
    expect(screen.getByText("โหมดตั้งค่าแบบง่าย")).toBeTruthy();
    expect(screen.getByText("ปรับตำแหน่งง่ายขึ้น")).toBeTruthy();

    const img = screen.getByRole("img", { name: "ภาพประกอบ" }) as HTMLImageElement;
    expect(img.src).toBe("https://example.com/shot.png");

    const linkBtn = screen.getByRole("button", { name: "หน้า GitHub" });
    fireEvent.click(linkBtn);
    expect(openSpy).toHaveBeenCalledWith("https://github.com/FordenHillson/ThaiW3Setup");
  });
});
