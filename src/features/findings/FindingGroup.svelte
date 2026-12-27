<!-- Findings with the same problem: what it is, what to do, and each place. -->
<script lang="ts">
  import type { RevealSecret } from "../../state/window-state";
  import FindingRow from "./FindingRow.svelte";
  import type { FindingGroup } from "./groups";
  import type { Selection } from "./selection.svelte";
  import { SEVERITIES } from "./severities";

  /** What is shown. */
  interface Props {
    /** The group. */
    group: FindingGroup;
    /** Which finding stands out. */
    selection: Selection;
    /** Gets the secret with this number. */
    revealSecret: RevealSecret;
  }

  const { group, selection, revealSecret }: Props = $props();
  const { icon: Icon, tone } = $derived(SEVERITIES[group.severity]);
</script>

<section aria-label={group.title}>
  <header>
    <h2 class={tone}><Icon size="1.125rem" />{group.title}</h2>
    <p>{group.advice}</p>
  </header>
  <ul>
    {#each group.findings as finding, index (index)}
      <FindingRow
        {finding}
        isSelected={finding === selection.finding}
        {revealSecret}
        onselect={() => {
          selection.showFinding(finding);
        }}
      />
    {/each}
  </ul>
</section>

<style>
  section,
  header {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  header {
    gap: var(--space-1);
  }

  h2 {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font: var(--type-heading);
  }

  .danger {
    color: var(--danger);
  }

  .warning {
    color: var(--warning);
  }

  .info {
    color: var(--info);
  }

  header p {
    max-width: 40rem;
    color: var(--text-muted);
  }
</style>
