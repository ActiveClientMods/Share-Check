<!-- What was found in a file. -->
<script lang="ts">
  import type { Report } from "../../backend/generated/Report";
  import { m } from "../../paraglide/messages";
  import FindingGroup from "./FindingGroup.svelte";
  import { groupFindings } from "./groups";

  /** What is shown. */
  interface Props {
    /** The report of the file. */
    report: Report;
  }

  const { report }: Props = $props();
</script>

{#each groupFindings(report.findings) as group (group.title)}
  <FindingGroup {group} />
{:else}
  <p>{m.nothingFound()}</p>
{/each}
