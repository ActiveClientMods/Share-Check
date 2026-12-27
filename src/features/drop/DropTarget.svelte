<!-- Shows that files held over the window can be dropped. -->
<script lang="ts">
  import { m } from "../../paraglide/messages";

  /** What it needs. */
  interface Props {
    /** Whether files are held over the window. */
    isOver: boolean;
  }

  const { isOver }: Props = $props();
</script>

<div class={{ "is-over": isOver }} aria-hidden={!isOver}>
  <p>{m.dropToCheck()}</p>
</div>

<style>
  div {
    position: fixed;
    inset: var(--space-2);
    display: grid;
    place-items: center;
    border: 2px solid var(--action);
    border-radius: var(--radius);
    opacity: 0;
    pointer-events: none;
    transition: opacity var(--fast) var(--ease);
  }

  .is-over {
    opacity: 1;
  }

  p {
    padding: var(--space-3) var(--space-4);
    border-radius: var(--radius);
    background: var(--raised);
    box-shadow: var(--shadow);
    font: var(--type-heading);
  }
</style>
