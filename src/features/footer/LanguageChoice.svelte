<!-- Changes the language of the window. -->
<script lang="ts">
  import { m } from "../../paraglide/messages";
  import { type Locale, locales, toLocale } from "../../paraglide/runtime";
  import type { Language } from "../../state/language.svelte";

  /** What it needs. */
  interface Props {
    /** The language of the window. */
    language: Language;
  }

  const { language }: Props = $props();

  /** The name of each language in itself, so everyone finds the own one. */
  const NAMES: Readonly<Record<Locale, string>> = { en: "English", de: "Deutsch" };
</script>

<label>
  {m.language()}
  <select
    value={language.choice ?? ""}
    onchange={(event) => {
      language.choose(toLocale(event.currentTarget.value));
    }}
  >
    <option value="">{m.languageOfWindows()}</option>
    {#each locales as locale (locale)}<option value={locale} lang={locale}>{NAMES[locale]}</option>{/each}
  </select>
</label>

<style>
  label {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-muted);
  }

  select {
    padding: var(--space-1);
    border: 1px solid var(--control-rule);
    border-radius: var(--radius-inner);
    background: var(--paper);
    color: var(--text);
    font: inherit;
  }

  select:hover {
    background: var(--hover);
  }
</style>
