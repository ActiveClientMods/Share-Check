import { describe, expect, test } from "bun:test";
import { render } from "@testing-library/svelte";
import OpenLog from "../../../../src/features/log/OpenLog.svelte";

describe("Given the button for the log", () => {
  describe("When the log can't be opened", () => {
    test("Then it says so", async () => {
      const { getByRole, findByRole } = render(OpenLog, { openLog: () => Promise.resolve(false) });

      getByRole("button", { name: "Open log" }).click();

      expect((await findByRole("alert")).textContent).toBe("The log could not be opened.");
    });
  });

  describe("When the log opens", () => {
    test("Then nothing else is shown", async () => {
      const { getByRole, queryByRole } = render(OpenLog, { openLog: () => Promise.resolve(true) });

      getByRole("button", { name: "Open log" }).click();
      await Promise.resolve();

      expect(queryByRole("alert")).toBeNull();
    });
  });
});
