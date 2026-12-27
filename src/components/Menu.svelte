<!-- A menu that opens at the pointer. Escape, a click elsewhere and each choice close it. -->
<script lang="ts">
  import type { MenuItem, OpenMenu } from "./menu";

  /** What it needs. */
  interface Props {
    /** The menu and where it opens. */
    menu: OpenMenu;
    /** Called when the menu closes. */
    onclose: () => void;
  }

  const { menu, onclose }: Props = $props();
  let element = $state<HTMLElement>();
  let width = $state(0);
  let height = $state(0);
  // A menu near the right or lower edge moves back into the window
  const left = $derived(Math.max(0, Math.min(menu.left, window.innerWidth - width)));
  const top = $derived(Math.max(0, Math.min(menu.top, window.innerHeight - height)));

  /** Had the focus before the menu opened. */
  let before: Element | null;

  $effect(() => {
    before = document.activeElement;
    element?.showPopover();
    element?.querySelector("button")?.focus();
  });

  /**
   * Gives the focus back when the menu closes, unless a click already moved it somewhere else.
   *
   * @param event - Says whether the menu opens or closes.
   */
  function giveFocusBack({ newState }: ToggleEvent): void {
    if (newState === "open") return;
    if (element?.contains(document.activeElement) && before instanceof HTMLElement) before.focus();
    onclose();
  }

  /**
   * Closes the menu and does what was chosen. Closing comes first, as it gives the focus back.
   *
   * @param item - The chosen item.
   */
  function choose(item: MenuItem): void {
    element?.hidePopover();
    item.action();
  }

  /**
   * Moves the focus with the arrow keys, Home and End. Tab closes the menu.
   *
   * @param event - The pressed key.
   */
  function moveWithKeys(event: KeyboardEvent): void {
    const items = Array.from(element?.querySelectorAll("button") ?? []);
    const current = items.findIndex((item) => item === document.activeElement);
    const targets: Readonly<Record<string, number>> = {
      ArrowUp: current - 1,
      ArrowDown: (current + 1) % items.length,
      Home: 0,
      End: -1,
    };
    const target = targets[event.key];
    if (target === undefined && event.key !== "Tab") return;
    event.preventDefault();
    if (target === undefined) element?.hidePopover();
    else items.at(target)?.focus();
  }
</script>

<div
  bind:this={element}
  bind:offsetWidth={width}
  bind:offsetHeight={height}
  popover="auto"
  role="menu"
  tabindex="-1"
  style:left="{left}px"
  style:top="{top}px"
  onkeydown={moveWithKeys}
  onbeforetoggle={giveFocusBack}
>
  {#each menu.groups as group, index (index)}
    {#if index > 0}<hr />{/if}
    {#each group as item (item.text)}
      <button
        type="button"
        role="menuitem"
        tabindex="-1"
        onclick={() => {
          choose(item);
        }}
      >
        {item.text}
        {#if item.key}<kbd aria-hidden="true">{item.key}</kbd>{/if}
      </button>
    {/each}
  {/each}
</div>

<style>
  div {
    position: fixed;
    inset: auto;
    min-width: 13rem;
    margin: 0;
    padding: var(--space-1);
    border: 1px solid var(--rule);
    border-radius: var(--radius);
    background: var(--raised);
    box-shadow: var(--shadow);
    color: var(--text);
  }

  button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-6);
    width: 100%;
    padding: var(--space-1) var(--space-3);
    border: 0;
    border-radius: var(--radius-inner);
    background: none;
    color: var(--text);
    font: var(--type-body);
    text-align: start;
  }

  button:hover {
    background: var(--hover);
  }

  button:focus-visible {
    outline-offset: -2px;
  }

  kbd {
    color: var(--text-muted);
    font: var(--type-small);
  }

  hr {
    margin: var(--space-1) 0;
    border: 0;
    border-top: 1px solid var(--rule);
  }
</style>
