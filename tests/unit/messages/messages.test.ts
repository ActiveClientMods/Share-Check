import { describe, expect, test } from "bun:test";
import de from "../../../messages/de.json";
import en from "../../../messages/en.json";

/**
 * Returns the values that a text leaves room for.
 *
 * @param message - The text, such as `Page {page}`, or several of them for one and many.
 * @returns Their names, sorted.
 */
function placeholders(message: unknown): string[] {
  return (JSON.stringify(message).match(/\{\w+\}/g) ?? []).sort();
}

describe("Given the English and the German texts", () => {
  describe("When they are compared", () => {
    test("Then both languages have the same ones in the same order", () => {
      expect(Object.keys(de)).toEqual(Object.keys(en));
    });

    test("Then each translation has the same values in it", () => {
      const german = Object.values(de).map((message) => placeholders(message));
      const english = Object.values(en).map((message) => placeholders(message));
      expect(german).toEqual(english);
    });
  });

  describe("When they are read", () => {
    test("Then none of them says that a file is safe", () => {
      expect(JSON.stringify(en)).not.toMatch(/\bsafe\b|\bsecure\b/i);
      expect(JSON.stringify(de)).not.toMatch(/\bsicher\b|unbedenklich/i);
    });
  });
});
