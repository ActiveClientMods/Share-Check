import { describe, expect, test } from "bun:test";
import { fileState } from "../../../../src/features/files/file-state";
import { property, reportOf } from "../../support/files";

describe("Given a checked file", () => {
  describe("When only things were found that most files have", () => {
    test("Then their number is shown without the colour of a warning", () => {
      const outcome = reportOf(property("title", "Offer"), property("program", "Invented Writer 7"));

      expect(fileState({ number: 1, name: "offer.pdf", outcome })).toMatchObject({ text: "2 findings", tone: "info" });
    });
  });

  describe("When one of the findings matters more", () => {
    test("Then the file has the colour of this one", () => {
      const outcome = reportOf(property("author", "Erika Muster"), property("title", "Offer"));

      expect(fileState({ number: 1, name: "offer.pdf", outcome })).toMatchObject({
        text: "2 findings",
        tone: "warning",
      });
    });
  });
});
