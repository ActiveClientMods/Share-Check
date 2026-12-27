import { describe, expect, test } from "bun:test";
import de from "../../../messages/de.json";
import en from "../../../messages/en.json";

/**
 * Returns the values that a text leaves room for.
 *
 * @param text - The text, such as `Checked: {checks}`.
 * @returns Their names, sorted.
 */
function placeholders(text: string): string[] {
  return (text.match(/\{\w+\}/g) ?? []).sort();
}

describe("Given the English and the German texts", () => {
  describe("When they are compared", () => {
    test("Then both languages have the same ones in the same order", () => {
      expect(Object.keys(de)).toEqual(Object.keys(en));
    });

    test("Then each translation has the same values in it", () => {
      const german = Object.values(de).map(placeholders);
      const english = Object.values(en).map(placeholders);
      expect(german).toEqual(english);
    });
  });

  describe("When they are read", () => {
    test("Then none of them says that a file is safe", () => {
      expect(Object.values(en).join("\n")).not.toMatch(/\bsafe\b|\bsecure\b/i);
      expect(Object.values(de).join("\n")).not.toMatch(/\bsicher\b|unbedenklich/i);
    });
  });
});
