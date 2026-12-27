import { describe, expect, test } from "bun:test";
import { render } from "@testing-library/svelte";
import PageHeading from "../../../src/components/PageHeading.svelte";

describe("Given a page with a title and a summary", () => {
  describe("When its heading is shown", () => {
    test("Then the title is the main heading and the summary follows it", () => {
      const { getByRole, getByText } = render(PageHeading, {
        title: "Share Check",
        summary: "Shows what a file reveals.",
      });

      const heading = getByRole("heading", { level: 1 });
      expect(heading.textContent).toBe("Share Check");
      expect(heading.nextElementSibling).toBe(getByText("Shows what a file reveals."));
    });
  });
});
