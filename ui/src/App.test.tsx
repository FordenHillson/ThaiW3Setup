import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";
import { mockIpc } from "./mocks/mockIpc";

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
  if (!HTMLElement.prototype.showPopover) {
    HTMLElement.prototype.showPopover = function showPopover() {};
  }
  if (!HTMLElement.prototype.hidePopover) {
    HTMLElement.prototype.hidePopover = function hidePopover() {};
  }
  if (typeof globalThis.ResizeObserver === "undefined") {
    globalThis.ResizeObserver = class ResizeObserver {
      observe() {}
      unobserve() {}
      disconnect() {}
    };
  }
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockImplementation(() => null);
});

beforeEach(() => {
  mockIpc.resetSurvey();
});

afterEach(() => {
  vi.restoreAllMocks();
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockImplementation(() => null);
  cleanup();
});

describe("App redesigned setup flows", () => {
  it("hydrates into LandingScreen with Easy/Advance cards and auto-opens SurveyDialog", async () => {
    render(<App />);

    await waitFor(() => {
      expect(screen.getByText("เลือกวิธีตั้งค่าภาษาไทย")).toBeTruthy();
      expect(screen.getByRole("button", { name: /ตั้งค่าแบบง่าย/ })).toBeTruthy();
      expect(screen.getByRole("button", { name: /โหมดขั้นสูง/ })).toBeTruthy();
    });

    await waitFor(
      () => {
        expect(
          screen.getByText("แบบสอบถามแนวทางการแปล DLC Songs of the Past"),
        ).toBeTruthy();
      },
      { timeout: 2500 },
    );
  });

  it("walks through Easy Setup Wizard, exposes Language Slot + ZIP button, and confirms Ink & Iron precheck", async () => {
    await mockIpc.markSurveySeen();
    const installSpy = vi.spyOn(mockIpc, "installMod");

    render(<App />);

    await waitFor(() => {
      expect(screen.getByRole("button", { name: /ตั้งค่าแบบง่าย/ })).toBeTruthy();
    });

    fireEvent.click(screen.getByRole("button", { name: /ตั้งค่าแบบง่าย/ }));

    // Step 1: Subtitle mode
    expect(screen.getByText("เลือกรูปแบบซับไตเติล")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: /ไทยอย่างเดียว/ }));

    // Step 2: Proper names -> skip straight to summary
    expect(screen.getByText("ชื่อตัวละคร เมือง และมอนสเตอร์")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: /ข้ามไปติดตั้งเลย/ }));

    // Summary: Language slot selector + paired Install & ZIP buttons
    expect(screen.getByText("พร้อมติดตั้งแล้ว")).toBeTruthy();
    expect(screen.getByText("ช่องภาษาในเกม")).toBeTruthy();
    expect(screen.getByRole("button", { name: /สร้างไฟล์ \.zip/ })).toBeTruthy();

    fireEvent.click(screen.getByRole("radio", { name: /แทน English/ }));
    expect(screen.getByText("English")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: /อัปเดตการติดตั้ง|ติดตั้งทีเดียวจบ/ }));

    await waitFor(() => {
      expect(screen.getByText("พบม็อด Ink and Iron")).toBeTruthy();
    });

    fireEvent.click(screen.getByRole("button", { name: "ติดตั้งพร้อมแพตช์" }));

    await waitFor(() => {
      expect(installSpy).toHaveBeenCalledTimes(1);
    });
    expect(installSpy.mock.calls[0][0].compat).toContain("inkandiron");
    expect(installSpy.mock.calls[0][0].slot).toBe("en");
  });

  it("opens condensed 5-tab Advance Mode with prominent ZIP export and Back to Landing", async () => {
    await mockIpc.markSurveySeen();

    render(<App />);

    await waitFor(() => {
      expect(screen.getByRole("button", { name: /โหมดขั้นสูง/ })).toBeTruthy();
    });

    fireEvent.click(screen.getByRole("button", { name: /โหมดขั้นสูง/ }));

    // Condensed 5-tab sidebar
    const mainNav = screen.getByRole("navigation", { name: "เมนูหลัก" });
    expect(within(mainNav).getAllByRole("button")).toHaveLength(5);
    expect(within(mainNav).getByRole("button", { name: "ติดตั้ง & .zip" })).toBeTruthy();
    expect(within(mainNav).getByRole("button", { name: "ซับ ฟอนต์ และจำลองในเกม" })).toBeTruthy();
    expect(within(mainNav).getByRole("button", { name: "ตำแหน่ง HUD" })).toBeTruthy();
    expect(within(mainNav).getByRole("button", { name: /คำแปลและแพตช์ใช้ร่วม/ })).toBeTruthy();
    expect(within(mainNav).getByRole("button", { name: "ค้นหาและโปรไฟล์" })).toBeTruthy();

    // ZIP button + Language slot visible directly on Install tab
    expect(screen.getByRole("button", { name: /สร้างไฟล์ \.zip/ })).toBeTruthy();
    expect(screen.getByText("ช่องภาษาในเกม")).toBeTruthy();

    // Navigate back to Landing
    fireEvent.click(screen.getByRole("button", { name: /โหมดง่าย \/ หน้าแรก/ }));
    expect(screen.getByText("เลือกวิธีตั้งค่าภาษาไทย")).toBeTruthy();
  });

  it("auto-opens Markdown UpdateDialog when a newer release exists without starting download", async () => {
    await mockIpc.markSurveySeen();
    vi.spyOn(mockIpc, "checkUpdateInfo").mockResolvedValue({
      updateAvailable: true,
      currentVersion: "0.8.0",
      isPortable: false,
      isMacos: false,
      canInAppUpdate: true,
      release: {
        version: "0.8.1",
        notes: "### มีอะไรใหม่\n- **โหมดตั้งค่าแบบง่าย**",
        download_url: "https://github.com/FordenHillson/ThaiW3Setup/releases/download/v0.8.1/ThaiW3Setup-0.8.1-setup.exe",
        page_url: "https://github.com/FordenHillson/ThaiW3Setup/releases/tag/v0.8.1",
      },
    });
    const updateSpy = vi.spyOn(mockIpc, "installAppUpdate");

    render(<App />);

    await waitFor(
      () => {
        expect(screen.getByRole("heading", { name: "มีอะไรใหม่" })).toBeTruthy();
      },
      { timeout: 2500 },
    );

    expect(updateSpy).not.toHaveBeenCalled();

    // Dismissing leaves the compact gold update bar on Landing + topbar badge
    fireEvent.click(screen.getByRole("button", { name: "ไว้ทีหลัง" }));

    await waitFor(() => {
      expect(screen.getByText("เวอร์ชันใหม่ v0.8.1")).toBeTruthy();
      expect(screen.getByRole("button", { name: /ดูรายละเอียด/ })).toBeTruthy();
    });
  });

  it("exposes the ขนาดจอ UI scale control and responds to presets and Ctrl+0 reset", async () => {
    await mockIpc.markSurveySeen();
    window.localStorage.removeItem("thaiw3_ui_scale");
    document.documentElement.style.removeProperty("--ui-scale");

    render(<App />);

    const scaleBtn = await screen.findByRole("button", { name: "ปรับขนาดหน้าจอ" });
    fireEvent.click(scaleBtn);

    fireEvent.click(screen.getByRole("button", { name: "ใหญ่" }));
    expect(document.documentElement.style.getPropertyValue("--ui-scale")).toBe("1.15");
    expect(scaleBtn.textContent).toContain("115%");

    fireEvent.keyDown(window, { key: "0", ctrlKey: true });
    await waitFor(() => {
      expect(document.documentElement.style.getPropertyValue("--ui-scale")).toBe("1");
    });
  });

  it("lets users customize proper names per category with live sentence examples in Step 2", async () => {
    await mockIpc.markSurveySeen();
    render(<App />);

    fireEvent.click(await screen.findByRole("button", { name: /ตั้งค่าแบบง่าย/ }));
    fireEvent.click(screen.getByRole("button", { name: /ไทยอย่างเดียว/ }));

    // Step 2 shows example sentences on preset cards + horizontal custom option
    expect(screen.getByText(/Geralt ออกล่า Griffin แถว White Orchard/)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: /ปรับแต่งเอง · เลือกส่วนที่จะแปลแยกแต่ละหมวด/ }));

    expect(screen.getByText("เลือกคำแปลชื่อเฉพาะแต่ละหมวด")).toBeTruthy();
    const townGroup = screen.getByRole("radiogroup", { name: "รูปแบบคำแปล ชื่อเมือง" });
    fireEvent.click(within(townGroup).getByRole("radio", { name: "อังกฤษเดิม" }));
    expect(screen.getByText(/ออกเดินทางไปยัง White Orchard ก่อนค่ำ/)).toBeTruthy();
  });

  it("portals Step 5 HUD fullscreen directly under document.body so it fills the entire viewport", async () => {
    await mockIpc.markSurveySeen();
    render(<App />);

    fireEvent.click(await screen.findByRole("button", { name: /ตั้งค่าแบบง่าย/ }));
    fireEvent.click(screen.getByRole("button", { name: /HUD/ }));
    fireEvent.click(screen.getByRole("button", { name: /ปรับตำแหน่ง HUD เอง/ }));

    fireEvent.click(screen.getByRole("button", { name: "ขยายเต็มจอ" }));

    const exitBtn = await screen.findByRole("button", { name: "ย่อหน้าต่าง" });
    const overlay = exitBtn.closest("div.fixed.inset-0");
    expect(overlay).toBeTruthy();
    expect(overlay?.parentElement).toBe(document.body);

    fireEvent.click(exitBtn);
    expect(screen.getByRole("button", { name: "ขยายเต็มจอ" })).toBeTruthy();
  });
});
