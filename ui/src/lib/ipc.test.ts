import { describe, expect, it } from "vitest";
import { getAppInfo } from "./ipc";

describe("ipc mock fallback", () => {
  it("returns valid AppInfo outside Tauri runtime", async () => {
    const info = await getAppInfo();
    expect(info.name).toBe("ThaiW3Setup");
    expect(info.version).toBe("1.0.0-alpha.1");
    expect(info.dataDir).toContain("ThaiW3Setup");
  });
});
