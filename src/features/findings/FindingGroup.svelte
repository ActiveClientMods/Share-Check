<!-- Findings with the same problem: what it is, what to do, and each place. -->
<script lang="ts">
  import { m } from "../../paraglide/messages";
  import type { FindingGroup } from "./groups";
  import { SEVERITIES } from "./severities";

  /** What is shown. */
  interface Props {
    /** The group. */
    group: FindingGroup;
  }

  const { group }: Props = $props();
  const { icon: Icon, tone } = $derived(SEVERITIES[group.severity]);
</script>

<section aria-label={group.title}>
  <header>
    <h2 class={tone}><Icon size="1.125rem" />{group.title}</h2>
    <p>{group.advice}</p>
  </header>
  <ul>
    {#each group.findings as { text, place }, index (index)}
      <li>
        <q>{text}</q>
        <p>
          {m.placePage({ page: place.page })}
          <small>{m.placeOnPage({ left: Math.round(place.area.left), top: Math.round(place.area.top) })}</small>
        </p>
      </li>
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

  header p {
    max-width: 40rem;
    color: var(--text-muted);
  }

  li {
    display: grid;
    grid-template-columns: 1fr 14rem;
    gap: var(--space-1) var(--space-6);
    padding: var(--space-3) 0;
    border-top: 1px solid var(--rule);
    /* Rows outside the view cost nothing, which matters with 1000 of them */
    content-visibility: auto;
    contain-intrinsic-height: auto 3.75rem;
  }

  q {
    font: var(--type-file);
    overflow-wrap: anywhere;
    quotes: none;
  }

  small {
    display: block;
    color: var(--text-muted);
    font: var(--type-small);
  }

  @media (width < 45rem) {
    li {
      grid-template-columns: 1fr;
    }
  }
</style>
