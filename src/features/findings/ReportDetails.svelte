<!-- What was found in a file. -->
<script lang="ts">
  import type { Report } from "../../backend/generated/Report";
  import { m } from "../../paraglide/messages";
  import FindingGroup from "./FindingGroup.svelte";
  import { groupFindings } from "./groups";
  import type { Selection } from "./selection.svelte";

  /** What is shown. */
  interface Props {
    /** The report of the file. */
    report: Report;
    /** Which finding stands out. */
    selection: Selection;
  }

  const { report, selection }: Props = $props();
</script>

{#each groupFindings(report.findings) as group (group.title)}
  <FindingGroup {group} {selection} />
{:else}
  <p>{m.nothingFound()}</p>
{/each}
