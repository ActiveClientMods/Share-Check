import { describe, expect, test } from "bun:test";
import { contrast, type Oklch } from "../support/oklch";

const css = await Bun.file(new URL("../../../src/styles/tokens.css", import.meta.url)).text();

/** One colour of a pair, such as `oklch(46% 0.1 65)`. */
const COLOR = String.raw`oklch\(([\d.]+)% ([\d.]+) ([\d.]+)\)`;
/** A token that is a pair of colours. */
const PAIR = new RegExp(String.raw`--([\w-]+): light-dark\(${COLOR}, ${COLOR}\);`, "g");

/** The colours by the name of their token, the light one first. */
const pairs = new Map<string, readonly [Oklch, Oklch]>();
for (const [, name = "", ...numbers] of css.matchAll(PAIR)) {
  const [l1 = 0, c1 = 0, h1 = 0, l2 = 0, c2 = 0, h2 = 0] = numbers.map(Number);
  pairs.set(name, [
    [l1 / 100, c1, h1],
    [l2 / 100, c2, h2],
  ]);
}

/**
 * Returns a colour of the interface.
 *
 * @param name - The name of its token.
 * @param mode - 0 for the light mode, 1 for the dark mode.
 * @returns The colour.
 * @throws When there is no such pair of colours.
 */
function color(name: string, mode: 0 | 1): Oklch {
  const pair = pairs.get(name);
  if (!pair) throw new Error(`There is no pair of colours named --${name}`);
  return pair[mode];
}

const SURFACES = ["paper", "side", "raised", "hover", "selected"];
/** What lies on which surface, and the contrast that WCAG AA asks for. */
const RULES = [
  { on: SURFACES, what: ["text", "text-muted", "action", "danger", "warning", "info"], least: 4.5 },
  { on: ["action", "action-hover"], what: ["on-action"], least: 4.5 },
  { on: ["paper", "side", "raised", "hover"], what: ["control-rule"], least: 3 },
];

describe("Given the colours of the interface", () => {
  describe.each([
    ["light", 0],
    ["dark", 1],
  ] as const)("When the %s mode is on", (_name, mode) => {
    for (const { on, what, least } of RULES) {
      test.each(on.flatMap((surface) => what.map((ink) => [ink, surface] as const)))(
        `Then %s on %s has a contrast of at least ${least}`,
        (ink, surface) => {
          expect(contrast(color(ink, mode), color(surface, mode))).toBeGreaterThanOrEqual(least);
        },
      );
    }
  });
});

describe("Given black and white", () => {
  describe("When their contrast is worked out", () => {
    test("Then it is the highest there is", () => {
      expect(contrast([0, 0, 0], [1, 0, 0])).toBeCloseTo(21, 1);
    });
  });
});
