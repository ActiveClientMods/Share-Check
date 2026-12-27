import { readFileSync, statSync } from "node:fs";
import { $, expect } from "@wdio/globals";
import { LOG } from "../support/paths";
import { startAgain } from "../support/start-again";
import { builtFile } from "../support/test-files";

describe("Given the open app without files", () => {
  describe("When a file with a covered name and a damaged one are checked", () => {
    it("Then the log says how it went, without their names and what is in them", async () => {
      const start = statSync(LOG).size;

      startAgain(builtFile("covered-name.pdf"), builtFile("damaged.pdf"));
      await expect($("nav [role=status]")).toHaveText("2 files, 1 with findings");

      const log = readFileSync(LOG).subarray(start).toString();
      expect(log).toContain("Files were added count=2");
      expect(log).toMatch(/Checked a file number=\d+ kind=Pdf findings=1/);
      expect(log).toMatch(/Could not check a file number=\d+ failure=Damaged/);
      expect(log).not.toMatch(/Erika|Muster|covered-name|damaged\.pdf/);
    });
  });
});
