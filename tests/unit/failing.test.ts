import { expect, test } from "bun:test";

test("This test fails on purpose to check the rules for main", () => {
  expect(true).toBe(false);
});
