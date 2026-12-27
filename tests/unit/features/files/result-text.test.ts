import { afterEach, describe, expect, test } from "bun:test";
import type { Finding } from "../../../../src/backend/generated/Finding";
import { resultText } from "../../../../src/features/files/result-text";
import { getLocale, overwriteGetLocale } from "../../../../src/paraglide/runtime";
import { comment, property, reportOf, secret } from "../../support/files";

const usualLocale = getLocale;

afterEach(() => {
  overwriteGetLocale(usualLocale);
});

/**
 * Writes the result of a file with these findings.
 *
 * @param findings - What was found.
 * @returns The text without what was checked, which comes first.
 */
function written(...findings: Finding[]): string {
  const [, ...groups] = resultText({ number: 0, name: "file", outcome: reportOf(...findings) }).split("\n\n");
  return groups.join("\n\n");
}

describe("Given a checked file", () => {
  describe("When its result is written as text", () => {
    test("Then it starts with the file, its kind and what was checked", () => {
      const text = resultText({ number: 0, name: "offer.pdf", outcome: reportOf(comment("Zu teuer?", "Erika")) });

      expect(text).toStartWith("offer.pdf\nPDF document, 1 finding\nChecked: Covered text\n\nComments\n");
    });

    test("Then a finding has its text, who wrote it and its place", () => {
      expect(written(comment("Zu teuer?\nBitte prüfen", "Erika Muster"))).toEndWith(
        "\n- Zu teuer?\n  Bitte prüfen\n  By Erika Muster\n  Page 1, 49 mm from the left, 46 mm from the top",
      );
    });

    test("Then secrets are masked, and all places are named or counted", () => {
      expect(written(secret("password", 0, [2, 5]))).toEndWith(
        "\n- ••••••••\n  password\n  Line 2, Column 5\n  Line 5, Column 5\n  and 1 more",
      );
    });

    test("Then a property says what it is", () => {
      expect(written(property("author", "Erika Muster"))).toEndWith("\n- Erika Muster\n  Author");
    });
  });

  describe("When the window is German", () => {
    test("Then the text is German too", () => {
      overwriteGetLocale(() => "de");

      expect(written(property("author", "Erika Muster"))).toEndWith("\n- Erika Muster\n  Autor");
    });
  });
});

describe("Given a file that could not be checked", () => {
  describe("When its result is written as text", () => {
    test("Then it says why", () => {
      const text = resultText({ number: 0, name: "offer.pdf", outcome: { status: "failure", failure: "damaged" } });

      expect(text).toMatch(/^offer\.pdf\n.*damaged/);
    });
  });
});
