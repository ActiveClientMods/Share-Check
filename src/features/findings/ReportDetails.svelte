<!-- What was found in a file, what was checked and what was not. -->
<script lang="ts">
  import { CHECKS, describeFinding, GAPS } from "./labels";
  import type { Report } from "../../backend/generated/Report";

  /** What is shown. */
  interface Props {
    /** The report of the file. */
    report: Report;
  }

  const { report }: Props = $props();
</script>

{#if report.findings.length > 0}
  <ul aria-label="Findings">
    {#each report.findings as finding, index (index)}
      <li>
        <q>{finding.text}</q>
        <p>{describeFinding(finding)}</p>
      </li>
    {/each}
  </ul>
{:else}
  <p>Nothing found in what was checked.</p>
{/if}
<p>Checked: {report.checked.map((check) => CHECKS[check]).join(", ")}</p>
{#if report.notChecked.length > 0}
  <p>Not checked: {report.notChecked.map((gap) => GAPS[gap]).join(", ")}</p>
{/if}
