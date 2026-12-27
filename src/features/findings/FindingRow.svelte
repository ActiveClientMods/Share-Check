<!-- One finding: its text, and its place. A place on a page is a button that shows it there. A property of
  the document has its name instead of a place. -->
<script lang="ts">
  import type { Finding } from "../../backend/generated/Finding";
  import { m } from "../../paraglide/messages";
  import type { RevealSecret } from "../../state/window-state";
  import { documentPlace, revealedText } from "./groups";
  import FurtherPlaces from "./FurtherPlaces.svelte";
  import PlaceText from "./PlaceText.svelte";
  import SecretText from "./SecretText.svelte";

  /** What it needs. */
  interface Props {
    /** The finding. */
    finding: Finding;
    /** Whether it stands out on the page. */
    isSelected: boolean;
    /** Shows it on the page. */
    onselect: () => void;
    /** Gets the secret with this number. */
    revealSecret: RevealSecret;
  }

  const { finding, isSelected, onselect, revealSecret }: Props = $props();
  const { place } = $derived(finding);
  const text = $derived(revealedText(finding));
  let row = $state<HTMLElement>();

  $effect(() => {
    if (isSelected) row?.scrollIntoView({ block: "nearest" });
  });
</script>

<li bind:this={row} class={{ "is-selected": isSelected }}>
  {#if finding.kind === "secret"}
    <SecretText name={finding.name} masked={finding.masked} reveal={() => revealSecret(finding.number)} />
  {:else}
    <div>
      <q>{text}</q>
      {#if "author" in finding && finding.author}
        <small>{m.commentBy({ author: finding.author })}</small>
      {/if}
      {#if finding.kind === "hiddenLayer" && finding.names.length > 0}
        <small>{m.hiddenLayer({ name: finding.names.join(", ") })}</small>
      {/if}
    </div>
  {/if}
  {#if place.kind === "page"}
    <button type="button" aria-pressed={isSelected} title={m.showOnPage()} onclick={onselect}>
      {m.placePage({ page: place.page })}
      <small>{m.placeOnPage({ left: Math.round(place.area.left), top: Math.round(place.area.top) })}</small>
    </button>
  {:else}
    <p><PlaceText {place} documentLabel={documentPlace(finding)} {text} /></p>
  {/if}
  {#if (finding.kind === "secret" || finding.kind === "personalData") && finding.count > 1}
    <FurtherPlaces places={finding.furtherPlaces} count={finding.count - 1} />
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

  /* Further places belong below the first one */
  li > :global(details) {
    grid-column: 2;
  }

  @container findings (width < 34rem) {
    li {
      grid-template-columns: 1fr;
    }

    li > :global(details) {
      grid-column: 1;
    }

    p,
    button {
      padding-inline: 0;
    }
  }
</style>
