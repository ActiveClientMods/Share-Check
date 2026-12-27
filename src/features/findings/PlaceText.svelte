<!-- Where a finding is, in words. -->
<script lang="ts">
  import type { Place } from "../../backend/generated/Place";
  import { m } from "../../paraglide/messages";
  import { insideLabel, REQUEST_PARTS, TEXT_PARTS } from "./labels";
  import Self from "./PlaceText.svelte";

  /** What is shown. */
  interface Props {
    /** The place. */
    place: Place;
    /** What is said about something that belongs to the document as a whole. */
    documentLabel: string;
    /** The text that was found. The start of its paragraph isn't shown when it is the same. */
    text: string;
  }

  const { place, documentLabel, text }: Props = $props();
</script>

{#if place.kind === "inside"}
  <Self place={place.place} {documentLabel} {text} />
  <small class="address">{insideLabel(place)}</small>
{:else if place.kind === "page"}
  {m.placePage({ page: place.page })}
{:else if place.kind === "paragraph"}
  {TEXT_PARTS[place.part]({ number: place.number })}
  {#if place.heading}<small>{m.placeBelow({ heading: place.heading })}</small>{/if}
  {#if place.excerpt && place.excerpt !== text}<small class="excerpt">{place.excerpt}</small>{/if}
{:else if place.kind === "sheet"}
  {m.placeSheet({ name: place.name })}
  {#if place.cells}<small>{place.cells}</small>{/if}
{:else if place.kind === "slide"}
  {m.placeSlide({ number: place.number })}
  {#if place.title}<small>{m.slideTitle({ title: place.title })}</small>{/if}
  {#if place.object}<small>{place.object}</small>{/if}
{:else if place.kind === "line"}
  {m.placeLine({ line: place.line })}
  <small>{m.placeColumn({ column: place.column })}</small>
{:else if place.kind === "request"}
  {m.placeRequest({ number: place.number, part: REQUEST_PARTS[place.part]() })}
  <small class="address">{place.method} {place.address}</small>
{:else}
  {documentLabel}
{/if}

<style>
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

  .address {
    overflow-wrap: anywhere;
  }
</style>
