<!-- What was found in a file. -->
<script lang="ts">
  import type { Report } from "../../backend/generated/Report";
  import { m } from "../../paraglide/messages";
  import type { RevealSecret } from "../../state/window-state";
  import FindingGroup from "./FindingGroup.svelte";
  import { groupFindings } from "./groups";
  import type { Selection } from "./selection.svelte";

  /** What is shown. */
  interface Props {
    /** The report of the file. */
    report: Report;
    /** Which finding stands out. */
    selection: Selection;
    /** Gets the secret with this number. */
    revealSecret: RevealSecret;
  }

  const { report, selection, revealSecret }: Props = $props();
</script>

{#each groupFindings(report) as group (group.title)}
  <FindingGroup {group} {selection} {revealSecret} />
{:else}
  <p>{m.nothingFound()}</p>
{/each}
