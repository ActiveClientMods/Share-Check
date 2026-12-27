import { describe, expect, test } from "bun:test";
import { FileList } from "../../../src/state/file-list.svelte";

describe("Given a list with one file", () => {
  describe("When more files are added", () => {
    test("Then they follow in their order, and the first new one is shown", () => {
      const list = new FileList();
      list.add([{ number: 0, name: "a.pdf" }], 0);

      list.add(
        [
          { number: 1, name: "b.pdf" },
          { number: 2, name: "a.pdf" },
        ],
        60_000,
      );

      expect(list.files.map((file) => file.name)).toEqual(["a.pdf", "b.pdf", "a.pdf"]);
      expect(list.selected?.name).toBe("b.pdf");
    });
  });
});

describe("Given a list with two files", () => {
  describe("When the check of one ends", () => {
    test("Then only this file has an outcome", () => {
      const list = new FileList();
      list.add([
        { number: 0, name: "a.pdf" },
        { number: 1, name: "b.pdf" },
      ]);

      list.finish(1, { status: "failure", failure: "damaged" });

      expect(list.files.map((file) => file.outcome)).toEqual([undefined, { status: "failure", failure: "damaged" }]);
    });
  });
});

describe("Given a file that Explorer just handed over", () => {
  describe("When the next one of the same selection comes a moment later", () => {
    test("Then the first one stays selected", () => {
      const list = new FileList();
      list.add([{ number: 0, name: "a.pdf" }], 0);
      list.add([{ number: 1, name: "b.pdf" }], 1500);
      list.add([{ number: 2, name: "c.pdf" }], 3000);

      expect(list.selected?.name).toBe("a.pdf");
    });
  });

  describe("When the user adds another one later", () => {
    test("Then the new one is selected", () => {
      const list = new FileList();
      list.add([{ number: 0, name: "a.pdf" }], 0);
      list.add([{ number: 1, name: "b.pdf" }], 2001);

      expect(list.selected?.name).toBe("b.pdf");
    });
  });
});
