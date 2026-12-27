import { describe, expect, test } from "bun:test";
import { FileList } from "../../../src/state/file-list.svelte";

describe("Given a list with one file", () => {
  describe("When more files are added", () => {
    test("Then they follow the first one in their order", () => {
      const list = new FileList();
      list.add([{ number: 0, name: "a.pdf" }]);

      list.add([
        { number: 1, name: "b.pdf" },
        { number: 2, name: "a.pdf" },
      ]);

      expect(list.files.map((file) => file.name)).toEqual(["a.pdf", "b.pdf", "a.pdf"]);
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
