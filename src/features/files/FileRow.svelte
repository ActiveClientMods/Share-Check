<!-- One file in the list, with its state and a button that takes it off the list. -->
<script lang="ts">
  import X from "@lucide/svelte/icons/x";
  import { m } from "../../paraglide/messages";
  import type { ListedFile } from "../../state/file-list.svelte";
  import { fileState } from "./file-state";

  /** What it needs. */
  interface Props {
    /** The file. */
    file: ListedFile;
    /** Whether the file is the one that is shown. */
    isSelected: boolean;
    /** Shows the file. */
    onselect: () => void;
    /** Takes the file off the list. */
    onremove: () => void;
    /** Called when a key is pressed. */
    onkeydown: (event: KeyboardEvent) => void;
  }

  const { file, isSelected, onselect, onremove, onkeydown }: Props = $props();
  const { text, icon: Icon, tone } = $derived(fileState(file));
  const tabindex = $derived(isSelected ? 0 : -1);
  let row = $state<HTMLElement>();

  $effect(() => {
    if (isSelected) row?.scrollIntoView({ block: "nearest" });
  });
</script>

<!-- A right click selects the file, so the menu is about the file that is shown -->
<li bind:this={row} oncontextmenu={onselect}>
  <button type="button" class="file" aria-current={isSelected} {tabindex} onclick={onselect} {onkeydown}>
    <span class="name" title={file.name}>{file.name}</span>
    <span class={["state", tone]}><Icon size="0.875rem" />{text}</span>
  </button>
  <button
    type="button"
    class="remove"
    aria-label={m.removeNamedFile({ name: file.name })}
    title={m.removeFile()}
    {tabindex}
    onclick={onremove}
  >
    <X size="1rem" />
  </button>
</li>

<style>
  li {
    position: relative;
  }

  button {
    border: 0;
    background: none;
    color: var(--text);
  }

  .file {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    width: 100%;
    padding: var(--space-2);
    padding-inline-end: var(--space-8);
    border-radius: var(--radius);
    text-align: start;
  }

  .file:hover {
    background: var(--hover);
  }

  .file[aria-current="true"] {
    background: var(--selected);
  }

  button:focus-visible {
    outline-offset: -2px;
  }

  .remove {
    position: absolute;
    inset-block-start: var(--space-1);
    inset-inline-end: var(--space-1);
    display: grid;
    place-items: center;
    padding: var(--space-1);
    border-radius: var(--radius-inner);
    color: var(--text-muted);
    opacity: 0;
    transition: opacity var(--fast) var(--ease);
  }

  li:hover .remove,
  .remove:focus-visible,
  .file[aria-current="true"] + .remove {
    opacity: 1;
  }

  .remove:hover {
    background: var(--hover);
    color: var(--text);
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

  .info {
    color: var(--info);
  }
</style>
