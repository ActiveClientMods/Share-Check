import { describe, expect, mock, test } from "bun:test";
import { fireEvent, render } from "@testing-library/svelte";
import StartPage from "../../../../src/features/start/StartPage.svelte";

describe("Given the window without files", () => {
  describe("When the main button is clicked", () => {
    test("Then files can be chosen", async () => {
      const chooseFiles = mock();
      const { getByRole } = render(StartPage, { chooseFiles });

      await fireEvent.click(getByRole("button", { name: "Choose files" }));

      expect(chooseFiles).toHaveBeenCalledTimes(1);
    });
  });
});
