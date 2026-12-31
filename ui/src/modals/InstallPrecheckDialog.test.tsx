import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { InstallPrecheckDialog } from "./InstallPrecheckDialog";
import type { InstallPrecheck } from "../lib/types";

beforeAll(() => {
  if (!HTMLDialogElement.prototype.showModal) {
    HTMLDialogElement.prototype.showModal = function showModal(this: HTMLDialogElement) {
      this.setAttribute("open", "");
    };
  }
  if (!HTMLDialogElement.prototype.close) {
    HTMLDialogElement.prototype.close = function close(this: HTMLDialogElement) {
      this.removeAttribute("open");
    };
  }
});

afterEach(() => {
  cleanup();
});

const INK_PRECHECK: InstallPrecheck = {
  legacyMods: [],
  renamedMods: [],
  foreignMods: [],
  compatConflicts: {},
  autoPatchMods: [
    {
      key: "inkandiron",
      label: "Ink and Iron - UI HUD",
      patch: "mod0000_ThaiPatch_InkAndIron",
      state: "no_patch",
      parts: ["mod0InkAndIron_WorldMap", "modInkAndIron_UI"],
      ignoredParts: ["modInkAndIron_MapInked"],
      hasExternalPatch: false,
    },
  ],
};

describe("InstallPrecheckDialog", () => {
  it("renders minimal Ink and Iron auto-patch prompt and fires confirm / skip actions", () => {
    const onConfirmWithPatch = vi.fn();
    const onSkipPatch = vi.fn();
    const onClose = vi.fn();

    render(
      <InstallPrecheckDialog
        open={true}
        mode="install"
        precheck={INK_PRECHECK}
        onConfirmWithPatch={onConfirmWithPatch}
        onSkipPatch={onSkipPatch}
        onClose={onClose}
      />,
    );

    expect(screen.getByText("พบม็อด Ink and Iron")).toBeTruthy();
    expect(screen.getByText("ดูรายละเอียด (แพตช์ 2 ส่วน · ข้าม 1 ส่วน)")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "ติดตั้งพร้อมแพตช์" }));
    expect(onConfirmWithPatch).toHaveBeenCalledTimes(1);
    expect(onClose).toHaveBeenCalledTimes(1);

    fireEvent.click(screen.getByRole("button", { name: "ข้ามแพตช์" }));
    expect(onSkipPatch).toHaveBeenCalledTimes(1);
  });

  it("unifies Ink and Iron auto-patch with conflicting Thai mods in one modal", () => {
    const combined: InstallPrecheck = {
      ...INK_PRECHECK,
      foreignMods: ["modThaiLanguage"],
    };

    render(
      <InstallPrecheckDialog
        open={true}
        mode="install"
        precheck={combined}
        onConfirmWithPatch={vi.fn()}
        onSkipPatch={vi.fn()}
        onClose={vi.fn()}
      />,
    );

    expect(screen.getByText("พบม็อดที่ต้องจัดการก่อนติดตั้ง")).toBeTruthy();
    expect(screen.getByText(/modThaiLanguage/)).toBeTruthy();
    expect(screen.getByRole("button", { name: "จัดการและติดตั้งพร้อมแพตช์" })).toBeTruthy();
  });

  it("renders export zip labels when exporting", () => {
    render(
      <InstallPrecheckDialog
        open={true}
        mode="export-zip"
        precheck={INK_PRECHECK}
        onConfirmWithPatch={vi.fn()}
        onSkipPatch={vi.fn()}
        onClose={vi.fn()}
      />,
    );

    expect(screen.getByText("รวมแพตช์ Ink and Iron ด้วยไหม?")).toBeTruthy();
    expect(screen.getByRole("button", { name: "สร้าง .zip พร้อมแพตช์" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "เฉพาะภาษาไทย" })).toBeTruthy();
  });
});
