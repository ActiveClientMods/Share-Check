/** Something that can be chosen in a menu. */
export interface MenuItem {
  /** What it does, in a few words. */
  readonly text: string;
  /** The key that does the same, as it is printed on the keyboard. */
  readonly key?: string;
  /** Called when it is chosen. */
  readonly action: () => void;
}

/** Items that belong together. A line separates them from the next ones. */
export type MenuGroup = readonly MenuItem[];

/** A menu and where it opens. */
export interface OpenMenu {
  /** What can be chosen. */
  readonly groups: readonly MenuGroup[];
  /** The distance from the left edge of the window, in pixels. */
  readonly left: number;
  /** The distance from the upper edge of the window, in pixels. */
  readonly top: number;
}
