<!-- What was found in a file, what was checked and what was not. -->
<script lang="ts">
  import { CHECKS, describeFinding, GAPS } from "./labels";
  import { m } from "../../paraglide/messages";
  import type { Report } from "../../backend/generated/Report";

  /** What is shown. */
  interface Props {
    /** The report of the file. */
    report: Report;
  }

  const { report }: Props = $props();
</script>

{#if report.findings.length > 0}
  <ul aria-label={m.findings()}>
    {#each report.findings as finding, index (index)}
      <li>
        <q>{finding.text}</q>
        <p>{describeFinding(finding)}</p>
      </li>
    {/each}
  </ul>
{:else}
  <p>{m.nothingFound()}</p>
{/if}
<p>{m.checked({ checks: report.checked.map((check) => CHECKS[check]()).join(", ") })}</p>
{#if report.notChecked.length > 0}
  <p>{m.notChecked({ gaps: report.notChecked.map((gap) => GAPS[gap]()).join(", ") })}</p>
{/if}
