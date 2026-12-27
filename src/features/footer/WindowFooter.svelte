<!-- The lower edge of the window, with what is needed now and then. -->
<script lang="ts">
  import type { Language } from "../../state/language.svelte";
  import OpenLog from "../log/OpenLog.svelte";
  import LanguageChoice from "./LanguageChoice.svelte";
  import PersonalDataChoice from "./PersonalDataChoice.svelte";

  /** What it needs. */
  interface Props {
    /** The language of the window. */
    language: Language;
    /** Whether logs are searched for data about people. */
    isSearchOn: boolean;
    /** Switches that search on or off. */
    searchPersonalData: (isOn: boolean) => void;
    /** Opens the log file and says whether that worked. */
    openLog: () => Promise<boolean>;
  }

  const { language, isSearchOn, searchPersonalData, openLog }: Props = $props();
</script>

<footer>
  <LanguageChoice {language} />
  <PersonalDataChoice isOn={isSearchOn} choose={searchPersonalData} />
  <OpenLog {openLog} />
</footer>

<style>
  footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-1) var(--space-3);
    padding: var(--space-1) var(--space-3) var(--space-1) var(--space-4);
    border-top: 1px solid var(--rule);
    background: var(--side);
    font: var(--type-small);
  }
</style>
