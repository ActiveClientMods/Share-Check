<!-- One finding: its text, and its place. A place on a page is a button that shows it there. A property of
  the document has its name instead of a place. -->
<script lang="ts">
  import type { Finding } from "../../backend/generated/Finding";
  import { m } from "../../paraglide/messages";
  import { revealedText } from "./groups";
  import { propertyLabel, TEXT_PARTS } from "./labels";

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
  const { place } = $derived(finding);
  const text = $derived(revealedText(finding));
  let row = $state<HTMLElement>();

  $effect(() => {
    if (isSelected) row?.scrollIntoView({ block: "nearest" });
  });
</script>

<li bind:this={row} class={{ "is-selected": isSelected }}>
  <div>
    <q>{text}</q>
    {#if "author" in finding && finding.author}
      <small>{m.commentBy({ author: finding.author })}</small>
    {/if}
  </div>
  {#if place.kind === "page"}
    <button type="button" aria-pressed={isSelected} title={m.showOnPage()} onclick={onselect}>
      {m.placePage({ page: place.page })}
      <small>{m.placeOnPage({ left: Math.round(place.area.left), top: Math.round(place.area.top) })}</small>
    </button>
  {:else if place.kind === "paragraph"}
    <p>
      {TEXT_PARTS[place.part]({ number: place.number })}
      {#if place.heading}<small>{m.placeBelow({ heading: place.heading })}</small>{/if}
      {#if place.excerpt && place.excerpt !== text}<small class="excerpt">{place.excerpt}</small>{/if}
    </p>
  {:else if place.kind === "sheet"}
    <p>
      {m.placeSheet({ name: place.name })}
      {#if place.cells}<small>{place.cells}</small>{/if}
    </p>
  {:else}
    <p>{finding.kind === "property" ? propertyLabel(finding.name) : m.placeDocument()}</p>
  {/if}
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

  div,
  p,
  button {
    padding: var(--space-1) var(--space-2);
  }

  div {
    padding-inline: 0;
    overflow-wrap: anywhere;
  }

  q {
    font: var(--type-file);
    quotes: none;
    /* Comments can have several lines */
    white-space: pre-line;
  }

  button {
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

  p {
    color: var(--text-muted);
  }

  small {
    display: block;
    color: var(--text-muted);
    font: var(--type-small);
  }

  .excerpt {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  @container findings (width < 34rem) {
    li {
      grid-template-columns: 1fr;
    }

    p,
    button {
      padding-inline: 0;
    }
  }
</style>
