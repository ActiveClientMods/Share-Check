<!-- Where a finding is, in words. -->
<script lang="ts">
  import type { Place } from "../../backend/generated/Place";
  import { describePlace } from "./place";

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
  const { main, details } = $derived(describePlace(place, { documentLabel, text }));
</script>

{#if details.length > 0}
  {main}
  <!-- The spaces keep the lines apart when they are read out or copied -->
  {#each details as detail, index (index)}{index > 0 ? " " : ""}<small class={detail.kind}>{detail.text}</small>{/each}
{:else}
  {main}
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
