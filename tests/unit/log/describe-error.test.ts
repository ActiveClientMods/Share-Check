import { describe, expect, test } from "bun:test";
import { describeError } from "../../../src/log/describe-error";

describe("Given an error whose message quotes a file", () => {
  describe("When it is described for the log", () => {
    test("Then only its name and the places in the code are left", () => {
      const error = new TypeError("Erika Muster\n    at Invented Street 1");

      const text = describeError(error);

      expect(text).toStartWith("TypeError at ");
      expect(text).toContain("describe-error.test.ts");
      expect(text).not.toContain("Erika");
      expect(text).not.toContain("Invented");
    });
  });
});

describe("Given something thrown that is no error", () => {
  describe("When it is described for the log", () => {
    test("Then only its type is left", () => {
      expect(describeError("Erika Muster")).toBe("string");
    });
  });
});
