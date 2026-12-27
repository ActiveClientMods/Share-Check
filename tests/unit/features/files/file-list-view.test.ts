import { beforeEach, describe, expect, test } from "bun:test";
import { fireEvent, render } from "@testing-library/svelte";
import FileListView from "../../../../src/features/files/FileListView.svelte";
import { FileList } from "../../../../src/state/file-list.svelte";
import { fakeActions } from "../../support/actions";
import { coveredText, reportOf } from "../../support/files";

describe("Given a list with three files", () => {
  let fileList: FileList;
  const actions = fakeActions();

  beforeEach(() => {
    actions.remove.mockClear();
    fileList = new FileList();
    fileList.add([
      { number: 0, name: "a.pdf" },
      { number: 1, name: "b.pdf" },
      { number: 2, name: "c.pdf" },
    ]);
  });

  describe("When one check still runs", () => {
    test("Then it says that files are checked", () => {
      fileList.finish(0, reportOf());
      const { getByRole } = render(FileListView, { fileList, actions });

      expect(getByRole("status").textContent).toBe("Checking 3 files");
    });
  });

  describe("When all checks ended", () => {
    test("Then each file has its state, and the sum is shown", () => {
      fileList.finish(0, reportOf(coveredText("Erika Muster"), coveredText("Invented price", "image")));
      fileList.finish(1, reportOf());
      fileList.finish(2, { status: "failure", failure: "damaged" });
      const { getByRole } = render(FileListView, { fileList, actions });

      expect(getByRole("status").textContent).toBe("3 files, 1 with findings");
      expect(getByRole("button", { name: /^a\.pdf/ }).textContent).toContain("2 findings");
      expect(getByRole("button", { name: /^b\.pdf/ }).textContent).toContain("Nothing found");
      expect(getByRole("button", { name: /^c\.pdf/ }).textContent).toContain("Not checked");
    });
  });

  describe("When the arrow keys, Home and End are pressed", () => {
    test("Then the selection and the focus move and stop at both ends", async () => {
      const { getByRole } = render(FileListView, { fileList, actions });
      getByRole("button", { name: /^a\.pdf/ }).focus();

      const visited: (string | undefined)[] = [];
      for (const key of ["ArrowUp", "ArrowDown", "End", "ArrowDown", "Home"]) {
        await fireEvent.keyDown(document.activeElement ?? document.body, { key });
        visited.push(fileList.selected?.name);
        expect(document.activeElement?.textContent).toContain(fileList.selected?.name ?? "nothing");
      }

      expect(visited).toEqual(["a.pdf", "b.pdf", "c.pdf", "c.pdf", "a.pdf"]);
    });
  });

  describe("When a file is clicked", () => {
    test("Then it is the current one", async () => {
      const { getByRole } = render(FileListView, { fileList, actions });

      await fireEvent.click(getByRole("button", { name: /^b\.pdf/ }));

      expect(getByRole("button", { name: /^b\.pdf/ }).getAttribute("aria-current")).toBe("true");
      expect(getByRole("button", { name: /^a\.pdf/ }).getAttribute("aria-current")).toBe("false");
    });
  });

  describe("When a file is clicked with the right button", () => {
    test("Then it is the current one, so the menu is about what is shown", async () => {
      const { getByRole } = render(FileListView, { fileList, actions });

      await fireEvent.contextMenu(getByRole("button", { name: /^b\.pdf/ }));

      expect(fileList.selected?.name).toBe("b.pdf");
    });
  });

  describe("When the remove button of a file is clicked", () => {
    test("Then this file is removed, also when another one is shown", async () => {
      const { getByRole } = render(FileListView, { fileList, actions });

      await fireEvent.click(getByRole("button", { name: "Remove b.pdf from list" }));

      expect(actions.remove.mock.calls).toEqual([[[1]]]);
    });
  });

  describe("When Delete is pressed on a file", () => {
    test("Then it is removed", async () => {
      const { getByRole } = render(FileListView, { fileList, actions });

      await fireEvent.keyDown(getByRole("button", { name: /^a\.pdf/ }), { key: "Delete" });

      expect(actions.remove.mock.calls).toEqual([[[0]]]);
    });
  });
});
