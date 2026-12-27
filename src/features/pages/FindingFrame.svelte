<!-- A frame around something that was found, on top of the picture of its page. -->
<script lang="ts">
  import type { Finding } from "../../backend/generated/Finding";
  import { revealedText } from "../findings/groups";
  import { SEVERITIES } from "../findings/severities";

  /** What it needs. */
  interface Props {
    /** The finding. */
    finding: Finding;
    /** Whether it stands out from the others. */
    isSelected: boolean;
    /** Makes it stand out. */
    onselect: () => void;
  }

  const { finding, isSelected, onselect }: Props = $props();
  const { place } = $derived(finding);
  const text = $derived(revealedText(finding));
</script>

<!-- The list of findings does the same with the keyboard, so Tab doesn't stop at each frame -->
{#if place.kind === "page"}
  <button
    type="button"
    class={SEVERITIES[finding.severity].tone}
    aria-pressed={isSelected}
    aria-label={text}
    title={text}
    tabindex="-1"
    style:left="{(100 * place.area.left) / place.pageSize.width}%"
    style:top="{(100 * place.area.top) / place.pageSize.height}%"
    style:width="{(100 * place.area.width) / place.pageSize.width}%"
    style:height="{(100 * place.area.height) / place.pageSize.height}%"
    onclick={onselect}
  ></button>
{/if}

<style>
  button {
    position: absolute;
    box-sizing: content-box;
    /* The frame lies around the finding and not on it */
    margin: calc(-1 * var(--space-1));
    padding: calc(var(--space-1) - 2px);
    border: 2px solid currentcolor;
    border-radius: var(--radius-inner);
    background: none;
    /* Without the light edges the frame would be lost on a black bar */
    box-shadow:
      0 0 0 1px var(--paper),
      inset 0 0 0 1px var(--paper);
  }

  button[aria-pressed="true"] {
    box-shadow:
      0 0 0 1px var(--paper),
      inset 0 0 0 1px var(--paper),
      0 0 0 3px currentcolor;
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
</style>
