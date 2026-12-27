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

  describe("When it is removed and another one comes a moment later", () => {
    test("Then the new one is selected, as nothing else is", () => {
      const list = new FileList();
      list.add([{ number: 0, name: "a.pdf" }], 0);
      list.remove([0]);
      list.add([{ number: 1, name: "b.pdf" }], 500);

      expect(list.selected?.name).toBe("b.pdf");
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

describe("Given a list with three files, of which the second is shown", () => {
  /**
   * Returns the list.
   *
   * @returns The list.
   */
  function threeFiles(): FileList {
    const list = new FileList();
    list.add([
      { number: 0, name: "a.pdf" },
      { number: 1, name: "b.pdf" },
      { number: 2, name: "c.pdf" },
    ]);
    list.select(1);
    return list;
  }

  test.each([
    ["the shown one is removed", [1], ["a.pdf", "c.pdf"], "c.pdf"],
    ["another one is removed", [0], ["b.pdf", "c.pdf"], "b.pdf"],
    ["the shown one and all after it are removed", [1, 2], ["a.pdf"], "a.pdf"],
    ["all are removed", [0, 1, 2], [], undefined],
  ])("When %s, then the nearest one that stays is shown", (_name, removed, left, shown) => {
    const list = threeFiles();

    list.remove(removed);

    expect(list.files.map((file) => file.name)).toEqual(left);
    expect(list.selected?.name).toBe(shown);
  });

  describe("When the outcome of a removed file still arrives", () => {
    test("Then it changes nothing", () => {
      const list = threeFiles();
      list.remove([1]);

      list.finish(1, { status: "failure", failure: "damaged" });

      expect(list.files).toEqual([
        { number: 0, name: "a.pdf" },
        { number: 2, name: "c.pdf" },
      ]);
    });
  });
});
