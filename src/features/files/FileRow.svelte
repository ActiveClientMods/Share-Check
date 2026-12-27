<!-- One file in the list, with its state. -->
<script lang="ts">
  import type { ListedFile } from "../../state/file-list.svelte";
  import { fileState } from "./file-state";

  /** What it needs. */
  interface Props {
    /** The file. */
    file: ListedFile;
    /** Whether the file is the one that is shown. */
    isSelected: boolean;
    /** Shows the file. */
    onclick: () => void;
    /** Called when a key is pressed. */
    onkeydown: (event: KeyboardEvent) => void;
  }

  const { file, isSelected, onclick, onkeydown }: Props = $props();
  const { text, icon: Icon, tone } = $derived(fileState(file));
  let row = $state<HTMLElement>();

  $effect(() => {
    if (isSelected) row?.scrollIntoView({ block: "nearest" });
  });
</script>

<button bind:this={row} type="button" aria-current={isSelected} tabindex={isSelected ? 0 : -1} {onclick} {onkeydown}>
  <span class="name" title={file.name}>{file.name}</span>
  <span class={["state", tone]}><Icon size="0.875rem" />{text}</span>
</button>

<style>
  button {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    width: 100%;
    padding: var(--space-2);
    border: 0;
    border-radius: var(--radius);
    background: none;
    color: var(--text);
    text-align: start;
  }

  button:hover {
    background: var(--hover);
  }

  button[aria-current="true"] {
    background: var(--selected);
  }

  button:focus-visible {
    outline-offset: -2px;
  }

  .name {
    overflow: hidden;
    max-width: 100%;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .state {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    font: var(--type-small);
  }

  .muted {
    color: var(--text-muted);
  }

  .danger {
    color: var(--danger);
  }

  .warning {
    color: var(--warning);
  }
</style>
