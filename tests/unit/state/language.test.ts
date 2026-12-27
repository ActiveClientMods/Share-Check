import { afterEach, describe, expect, spyOn, test } from "bun:test";
import { Language } from "../../../src/state/language.svelte";

const languages = spyOn(navigator, "languages", "get");

afterEach(() => {
  localStorage.clear();
  languages.mockReset();
});

describe("Given a window in which no language was chosen", () => {
  describe("When Windows is German, English or something else", () => {
    test("Then the texts are German, or else English", () => {
      const language = new Language(localStorage);

      for (const [ofWindows, expected] of [
        [["de-AT", "en"], "de"],
        [["en-GB"], "en"],
        [["fr-FR"], "en"],
      ] as const) {
        languages.mockReturnValue(ofWindows);
        expect(language.locale).toBe(expected);
      }
      expect(language.choice).toBeUndefined();
    });
  });
});

describe("Given an English Windows", () => {
  describe("When German is chosen", () => {
    test("Then it stays until the language of Windows is chosen again", () => {
      languages.mockReturnValue(["en-US"]);

      new Language(localStorage).choose("de");
      expect(new Language(localStorage).locale).toBe("de");

      new Language(localStorage).choose(undefined);
      expect(new Language(localStorage).locale).toBe("en");
    });
  });

  describe("When the kept language isn't known, as after a newer version was installed", () => {
    test("Then the language of Windows is used", () => {
      languages.mockReturnValue(["en-US"]);
      localStorage.setItem("language", "xx");

      expect(new Language(localStorage).locale).toBe("en");
    });
  });
});
