import { cleanup, render, screen, waitFor } from "@testing-library/react";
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
  cleanup();
});

describe("App startup and survey popup", () => {
  it("hydrates from loading state into AppShell without hook errors and auto-opens SurveyDialog", async () => {
    render(<App />);

    await waitFor(() => {
      expect(screen.getByRole("button", { name: /แบบสอบถาม/ })).toBeTruthy();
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
});
