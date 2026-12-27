<!-- One finding: its text, and its place as a button that shows it on the page. -->
<script lang="ts">
  import type { Finding } from "../../backend/generated/Finding";
  import { m } from "../../paraglide/messages";

  /** What it needs. */
  interface Props {
    /** The finding. */
    finding: Finding;
    /** Whether it stands out on the page. */
    isSelected: boolean;
    /** Shows it on the page. */
    onselect: () => void;
  }

  const { finding, isSelected, onselect }: Props = $props();
  const { page, area } = $derived(finding.place);
  let row = $state<HTMLElement>();

  $effect(() => {
    if (isSelected) row?.scrollIntoView({ block: "nearest" });
  });
</script>

<li bind:this={row} class={{ "is-selected": isSelected }}>
  <q>{finding.text}</q>
  <button type="button" aria-pressed={isSelected} title={m.showOnPage()} onclick={onselect}>
    {m.placePage({ page })}
    <small>{m.placeOnPage({ left: Math.round(area.left), top: Math.round(area.top) })}</small>
  </button>
</li>

<style>
  li {
    display: grid;
    grid-template-columns: 1fr 15.5rem;
    align-items: start;
    gap: var(--space-1) var(--space-6);
    padding: var(--space-2);
    border-top: 1px solid var(--rule);
    /* Rows outside the view cost nothing, which matters with 1000 of them */
    content-visibility: auto;
    contain-intrinsic-height: auto 3.75rem;
  }

  .is-selected {
    background: var(--selected);
  }

  q {
    padding: var(--space-1) 0;
    font: var(--type-file);
    overflow-wrap: anywhere;
    quotes: none;
  }

  button {
    padding: var(--space-1) var(--space-2);
    border: 0;
    border-radius: var(--radius-inner);
    background: none;
    color: var(--action);
    font: var(--type-body);
    text-align: start;
  }

  button:hover {
    background: var(--hover);
  }

  button:focus-visible {
    outline-offset: -2px;
  }

  small {
    display: block;
    color: var(--text-muted);
    font: var(--type-small);
  }

  @container findings (width < 34rem) {
    li {
      grid-template-columns: 1fr;
    }

    q,
    button {
      padding-inline: 0;
    }
  }
</style>
