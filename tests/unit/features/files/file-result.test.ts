import { afterEach, describe, expect, mock, spyOn, test } from "bun:test";
import { fireEvent, render, waitFor } from "@testing-library/svelte";
import FileResult from "../../../../src/features/files/FileResult.svelte";
import { logReport } from "../../support/files";
import { getLocale, overwriteGetLocale } from "../../../../src/paraglide/runtime";

const usualLocale = getLocale;

afterEach(() => {
  overwriteGetLocale(usualLocale);
});

describe("Given a file that was added", () => {
  describe("When its check still runs", () => {
    test("Then this is shown and announced as busy", () => {
      const { getByRole, getByText } = render(FileResult, {
        file: { number: 0, name: "offer.pdf" },
        checkAgain: mock(),
        drawPage: mock(),
        revealSecret: mock(),
      });

      expect(getByRole("article").getAttribute("aria-busy")).toBe("true");
      expect(getByText("Checking")).toBeTruthy();
    });
  });

  describe("When its result is copied", () => {
    test("Then the text is in the clipboard, and it says so", async () => {
      const write = spyOn(navigator.clipboard, "writeText").mockResolvedValue();
      const { getByRole } = render(FileResult, {
        file: { number: 0, name: "server.log", outcome: logReport() },
        checkAgain: mock(),
        drawPage: mock(),
        revealSecret: mock(),
      });
      expect(getByRole("status").textContent).toBe("");

      await fireEvent.click(getByRole("button", { name: "Copy result" }));

      expect(write.mock.calls[0]?.[0]).toStartWith("server.log\n");
      await waitFor(() => {
        expect(getByRole("status").textContent).toBe("Copied");
      });
      write.mockRestore();
    });
  });

  describe("When it is damaged", () => {
    test("Then it says that nothing was checked", () => {
      const { getByText } = render(FileResult, {
        file: { number: 0, name: "offer.pdf", outcome: { status: "failure", failure: "damaged" } },
        checkAgain: mock(),
        drawPage: mock(),
        revealSecret: mock(),
      });

      expect(getByText(/damaged, so nothing in it was checked/)).toBeTruthy();
    });
  });

  describe("When it needs a password and Windows is German", () => {
    test("Then it says so in German", () => {
      overwriteGetLocale(() => "de");

      const { getByText } = render(FileResult, {
        file: { number: 0, name: "Angebot.pdf", outcome: { status: "failure", failure: "encrypted" } },
        checkAgain: mock(),
        drawPage: mock(),
        revealSecret: mock(),
      });

      expect(getByText(/mit einem Passwort geschützt/)).toBeTruthy();
    });
  });

  describe("When the user wants to check it again", () => {
    test("Then a button does that", async () => {
      const checkAgain = mock();
      const { getByRole } = render(FileResult, {
        file: { number: 0, name: "offer.pdf" },
        checkAgain,
        drawPage: mock(),
        revealSecret: mock(),
      });

      await fireEvent.click(getByRole("button", { name: "Check again" }));

      expect(checkAgain).toHaveBeenCalledTimes(1);
    });
  });
});
