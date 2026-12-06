import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import type { SurveyState } from "../lib/types";
import { SurveyDialog } from "./SurveyDialog";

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

function makeState(overrides: Partial<SurveyState> = {}): SurveyState {
  return {
    surveyId: "dlc-songs-of-the-past",
    configured: true,
    isOpen: true,
    seen: false,
    shouldAutoPopup: true,
    myChoice: null,
    counts: null,
    ...overrides,
  };
}

describe("SurveyDialog", () => {
  it("renders question and 2 options without counts before voting", () => {
    render(
      <SurveyDialog
        open={true}
        onClose={vi.fn()}
        state={makeState()}
        loading={false}
        submitting={false}
        error={null}
        onSubmit={vi.fn().mockResolvedValue(true)}
        onRefresh={vi.fn()}
        onClearError={vi.fn()}
      />,
    );

    expect(screen.getByText("แบบสอบถามแนวทางการแปล DLC Songs of the Past")).toBeTruthy();
    expect(screen.getByAltText(/Songs of the Past/i)).toBeTruthy();
    expect(screen.getByText("คอมมูนิตี้ช่วยกันแปลเหมือนเดิม / รอแปลมือ")).toBeTruthy();
    expect(screen.getByText("เลือกการแปล AI เพื่อให้ได้เล่นใน Day 1")).toBeTruthy();
    expect(screen.getByRole("button", { name: "ข้ามไปก่อน" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "ส่งคำตอบ" })).toBeTruthy();
    expect(screen.queryByText(/ผลโหวตจริงล่าสุด/)).toBeNull();
  });

  it("shows validation message when submitting without selecting an option", async () => {
    const onSubmit = vi.fn().mockResolvedValue(true);
    render(
      <SurveyDialog
        open={true}
        onClose={vi.fn()}
        state={makeState()}
        loading={false}
        submitting={false}
        error={null}
        onSubmit={onSubmit}
        onRefresh={vi.fn()}
        onClearError={vi.fn()}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "ส่งคำตอบ" }));
    expect(screen.getByText("กรุณาเลือกคำตอบ 1 ข้อก่อนส่ง")).toBeTruthy();
    expect(onSubmit).not.toHaveBeenCalled();
  });

  it("submits selected choice", async () => {
    const onSubmit = vi.fn().mockResolvedValue(true);
    render(
      <SurveyDialog
        open={true}
        onClose={vi.fn()}
        state={makeState()}
        loading={false}
        submitting={false}
        error={null}
        onSubmit={onSubmit}
        onRefresh={vi.fn()}
        onClearError={vi.fn()}
      />,
    );

    const manualRadio = screen.getByDisplayValue("community_manual");
    fireEvent.click(manualRadio);
    fireEvent.click(screen.getByRole("button", { name: "ส่งคำตอบ" }));

    await waitFor(() => {
      expect(onSubmit).toHaveBeenCalledWith("community_manual");
    });
  });

  it("shows real vote tally after voting and allows switching choice", async () => {
    const onSubmit = vi.fn().mockResolvedValue(true);
    render(
      <SurveyDialog
        open={true}
        onClose={vi.fn()}
        state={makeState({
          seen: true,
          shouldAutoPopup: false,
          myChoice: "community_manual",
          counts: { communityManual: 150, aiDay1: 50, total: 200 },
        })}
        loading={false}
        submitting={false}
        error={null}
        onSubmit={onSubmit}
        onRefresh={vi.fn()}
        onClearError={vi.fn()}
      />,
    );

    expect(screen.getByText("คำตอบของคุณ")).toBeTruthy();
    expect(screen.getByText("75.0%")).toBeTruthy();
    expect(screen.getByText("25.0%")).toBeTruthy();
    expect(screen.getByText(/รวมทั้งหมด 200 เครื่อง/)).toBeTruthy();

    fireEvent.click(screen.getByDisplayValue("ai_day1"));
    const saveNewBtn = screen.getByRole("button", { name: "บันทึกคำตอบใหม่" });
    fireEvent.click(saveNewBtn);

    await waitFor(() => {
      expect(onSubmit).toHaveBeenCalledWith("ai_day1");
    });
  });

  it("disables options and shows summary banner when survey is closed", () => {
    render(
      <SurveyDialog
        open={true}
        onClose={vi.fn()}
        state={makeState({
          isOpen: false,
          seen: true,
          shouldAutoPopup: false,
          myChoice: null,
          counts: { communityManual: 80, aiDay1: 20, total: 100 },
        })}
        loading={false}
        submitting={false}
        error={null}
        onSubmit={vi.fn().mockResolvedValue(true)}
        onRefresh={vi.fn()}
        onClearError={vi.fn()}
      />,
    );

    expect(screen.getByText("ปิดรับความคิดเห็นแล้ว")).toBeTruthy();
    expect(screen.getByText("80.0%")).toBeTruthy();
    expect((screen.getByDisplayValue("community_manual") as HTMLInputElement).disabled).toBe(true);
    expect((screen.getByDisplayValue("ai_day1") as HTMLInputElement).disabled).toBe(true);
  });
});
