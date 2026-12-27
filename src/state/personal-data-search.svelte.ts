/** Where the choice is kept in the storage. */
const KEY = "personal-data";

/** What is kept when the search is on. Nothing is kept when it is off. */
const ON = "on";

/** Whether logs are searched for data about people. It is off until the user switches it on. */
export class PersonalDataSearch {
  readonly #storage: Storage;
  #isOn = $state(false);

  /**
   * Reads the choice from the last time.
   *
   * @param storage - Keeps the choice when the app is closed.
   */
  constructor(storage: Storage) {
    this.#storage = storage;
    this.#isOn = storage.getItem(KEY) === ON;
  }

  /**
   * Whether the search is on.
   *
   * @returns The choice of the user.
   */
  get isOn(): boolean {
    return this.#isOn;
  }

  /**
   * Switches the search on or off and keeps that for the next time.
   *
   * @param isOn - Whether to search.
   */
  choose(isOn: boolean): void {
    this.#isOn = isOn;
    if (isOn) this.#storage.setItem(KEY, ON);
    else this.#storage.removeItem(KEY);
  }
}
