<!-- A button with an optional icon in front of its text. -->
<script lang="ts">
  import type { Component, Snippet } from "svelte";

  /** What the button needs. */
  interface Props {
    /** The most important action of the window is `primary`. All others are `plain`. */
    look?: "primary" | "plain";
    /** The icon in front of the text. */
    icon?: Component<{ size: string }>;
    /** Called on a click. */
    onclick: () => void;
    /** The text. */
    children: Snippet;
  }

  const { look = "plain", icon: Icon, onclick, children }: Props = $props();
</script>

<button type="button" class={look} {onclick}>
  {#if Icon}<Icon size="1rem" />{/if}
  {@render children()}
</button>

<style>
  button {
    display: inline-flex;
    align-items: center;
    flex-shrink: 0;
    justify-content: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-4);
    border: 1px solid var(--control-rule);
    border-radius: var(--radius);
    background: var(--paper);
    color: var(--text);
    transition: transform var(--fast) var(--ease);
  }

  button:hover {
    background: var(--hover);
  }

  button:active {
    transform: scale(0.98);
  }

  .primary {
    border-color: var(--action);
    background: var(--action);
    color: var(--on-action);
  }

  .primary:hover {
    border-color: var(--action-hover);
    background: var(--action-hover);
  }
</style>
