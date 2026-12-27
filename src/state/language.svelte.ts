import { baseLocale, extractLocaleFromNavigator, type Locale, toLocale } from "../paraglide/runtime";

/** Where the choice is kept in the storage. */
const KEY = "language";

/**
 * The language of the window. It is that of Windows until the user chooses another one. The texts read it
 * each time they are shown, so a change is seen at once.
 */
export class Language {
  readonly #storage: Storage;
  #choice = $state<Locale>();

  /**
   * Reads the choice from the last time.
   *
   * @param storage - Keeps the choice when the app is closed.
   */
  constructor(storage: Storage) {
    this.#storage = storage;
    this.#choice = toLocale(storage.getItem(KEY));
  }

  /**
   * What the user chose.
   *
   * @returns The language, or `undefined` when it is that of Windows.
   */
  get choice(): Locale | undefined {
    return this.#choice;
  }

  /**
   * The language of the texts.
   *
   * @returns The chosen one, that of Windows, or English when there are no texts in that.
   */
  get locale(): Locale {
    return this.#choice ?? extractLocaleFromNavigator() ?? baseLocale;
  }

  /**
   * Changes the language and keeps it for the next time.
   *
   * @param choice - The language, or `undefined` for that of Windows.
   */
  choose(choice: Locale | undefined): void {
    this.#choice = choice;
    if (choice) this.#storage.setItem(KEY, choice);
    else this.#storage.removeItem(KEY);
  }
}
