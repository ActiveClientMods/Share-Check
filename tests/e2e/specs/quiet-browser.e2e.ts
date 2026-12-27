import { execFileSync } from "node:child_process";
import { expect } from "@wdio/globals";

/** Prints how the browser of the app under test was started. */
const FIND_BROWSER = `
Get-CimInstance Win32_Process -Filter "Name = 'msedgewebview2.exe'" |
  Where-Object { $_.CommandLine -match 'sharecheck\\.e2e' -and $_.CommandLine -notmatch '--type=' } |
  ForEach-Object CommandLine`;

describe("Given the open app", () => {
  describe("When Windows starts the browser that shows the window", () => {
    it("Then it keeps crash reports here, loads no parts and looks for no proxy", () => {
      const start = execFileSync("powershell.exe", ["-NoProfile", "-Command", FIND_BROWSER], { encoding: "utf8" });

      expect(start).toContain("--edge-webview-disable-crash-reporting=1");
      expect(start).toContain("--disable-component-update");
      expect(start).toContain("--disable-background-networking");
      expect(start).toContain("--no-proxy-server");
      expect(start).toContain("msSmartScreenProtection");
    });
  });
});
