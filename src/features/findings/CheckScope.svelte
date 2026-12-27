<!-- What was checked in a file and what was not, one line each. -->
<script lang="ts">
  import Info from "@lucide/svelte/icons/info";
  import type { Report } from "../../backend/generated/Report";
  import { m } from "../../paraglide/messages";
  import { CHECKS, GAPS } from "./labels";

  /** What is shown. */
  interface Props {
    /** The report of the file. */
    report: Report;
  }

  const { report }: Props = $props();
  const checks = $derived(report.checked.map((check) => CHECKS[check]()).join(", "));
  const gaps = $derived(report.notChecked.map((gap) => GAPS[gap]()).join(", "));
</script>

<p>{m.checked({ checks })}</p>
{#if gaps}<p class="gaps"><Info size="1rem" />{m.notChecked({ gaps })}</p>{/if}

<style>
  p {
    color: var(--text-muted);
  }

  .gaps {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    color: var(--info);
  }

  .gaps > :global(svg) {
    flex-shrink: 0;
    align-self: center;
  }
</style>
