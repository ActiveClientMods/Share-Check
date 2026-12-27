import { mock } from "bun:test";
import type { FileActions } from "../../../src/state/window-state";

/** The actions of the window, of which a test can ask how they were called. */
export type FakeActions = {
  readonly [Name in keyof FileActions]: ReturnType<typeof mock<FileActions[Name]>>;
};

/**
 * Returns actions that do nothing.
 *
 * @returns The actions.
 */
export function fakeActions(): FakeActions {
  return {
    chooseFiles: mock(),
    checkAgain: mock(),
    drawPage: mock(() => Promise.resolve(undefined)),
    revealSecret: mock(() => Promise.resolve(undefined)),
    remove: mock(),
  };
}
