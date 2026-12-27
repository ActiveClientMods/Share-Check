<!-- A small button that only has an icon. Its text is shown when the pointer rests on it. -->
<script lang="ts">
  import type { Component } from "svelte";

  /** What the button needs. */
  interface Props {
    /** The icon. */
    icon: Component<{ size: string }>;
    /** What it does, for the pointer and for screen readers. */
    label: string;
    /** Whether it can't be used now. */
    isDisabled?: boolean;
    /** Called on a click. */
    onclick: () => void;
  }

  const { icon: Icon, label, isDisabled = false, onclick }: Props = $props();
</script>

<!-- A button that is really disabled would lose the focus, for example on the last page -->
<button
  type="button"
  aria-label={label}
  title={label}
  aria-disabled={isDisabled}
  onclick={() => {
    if (!isDisabled) onclick();
  }}
>
  <Icon size="1.125rem" />
</button>

<style>
  button {
    display: grid;
    place-items: center;
    padding: var(--space-2);
    border: 0;
    border-radius: var(--radius);
    background: none;
    color: var(--text);
  }

  button:hover {
    background: var(--hover);
  }

  button[aria-disabled="true"] {
    background: none;
    color: var(--control-rule);
    cursor: default;
  }
</style>
