<!-- A frame around something that was found, on top of the picture of its page. -->
<script lang="ts">
  import type { Finding } from "../../backend/generated/Finding";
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
  const { area, pageSize } = $derived(finding.place);
</script>

<!-- The list of findings does the same with the keyboard, so Tab doesn't stop at each frame -->
<button
  type="button"
  class={SEVERITIES[finding.severity].tone}
  aria-pressed={isSelected}
  aria-label={finding.text}
  title={finding.text}
  tabindex="-1"
  style:left="{(100 * area.left) / pageSize.width}%"
  style:top="{(100 * area.top) / pageSize.height}%"
  style:width="{(100 * area.width) / pageSize.width}%"
  style:height="{(100 * area.height) / pageSize.height}%"
  onclick={onselect}
></button>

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
</style>
