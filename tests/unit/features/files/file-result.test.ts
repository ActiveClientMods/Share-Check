import { afterEach, describe, expect, mock, test } from "bun:test";
import { fireEvent, render } from "@testing-library/svelte";
import FileResult from "../../../../src/features/files/FileResult.svelte";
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
