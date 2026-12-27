<!-- The other places of a secret or of data about a person, which open on a click. -->
<script lang="ts">
  import type { Place } from "../../backend/generated/Place";
  import { m } from "../../paraglide/messages";
  import PlaceText from "./PlaceText.svelte";

  /** What is shown. */
  interface Props {
    /** The places. There can be fewer than were counted. */
    places: readonly Place[];
    /** How many further places there are. */
    count: number;
  }

  const { places, count }: Props = $props();
</script>

<details>
  <summary>{m.furtherPlaces({ count })}</summary>
  <ul>
    {#each places as place, index (index)}
      {#if place.kind !== "page"}<li><PlaceText {place} documentLabel={m.placeDocument()} text="" /></li>{/if}
    {/each}
    {#if count > places.length}<li>{m.uncountedPlaces({ count: count - places.length })}</li>{/if}
  </ul>
</details>

<style>
  details {
    padding: 0 var(--space-2);
    color: var(--text-muted);
  }

  summary {
    border-radius: var(--radius-inner);
    color: var(--action);
  }

  summary:hover {
    background: var(--hover);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-1) 0 var(--space-1) var(--space-4);
  }

  @container findings (width < 34rem) {
    details {
      padding-inline: 0;
    }
  }
</style>
