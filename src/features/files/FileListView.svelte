<!-- All files with their state. The arrow keys move through them, and Delete takes one off the list. -->
<script lang="ts">
  import Plus from "@lucide/svelte/icons/plus";
  import Button from "../../components/Button.svelte";
  import { m } from "../../paraglide/messages";
  import type { FileList } from "../../state/file-list.svelte";
  import type { FileActions } from "../../state/window-state";
  import FileRow from "./FileRow.svelte";
  import { describeProgress } from "./progress";

  /** What it needs. */
  interface Props {
    /** The files. */
    fileList: FileList;
    /** What the user can do with the files. */
    actions: FileActions;
  }

  const { fileList, actions }: Props = $props();
  /** How many buttons a row has. The first one shows the file. */
  const ROW_BUTTONS = 2;

  let list = $state<HTMLElement>();

  /**
   * Moves the focus and the selection with the arrow keys, Home and End. Delete takes the selected
   * file off the list.
   *
   * @param event - The pressed key.
   */
  function moveWithKeys(event: KeyboardEvent): void {
    if (event.key === "Delete" && fileList.selected) {
      actions.remove([fileList.selected.number]);
      return;
    }
    const last = fileList.files.length - 1;
    const current = fileList.files.findIndex((file) => file.number === fileList.selected?.number);
    const targets: Readonly<Record<string, number>> = {
      ArrowUp: Math.max(0, current - 1),
      ArrowDown: Math.min(last, current + 1),
      Home: 0,
      End: last,
    };
    const target = targets[event.key];
    const file = target === undefined ? undefined : fileList.files[target];
    if (target === undefined || !file) return;
    event.preventDefault();
    fileList.select(file.number);
    list?.querySelectorAll("button")[ROW_BUTTONS * target]?.focus();
  }
</script>

<nav aria-label={m.files()}>
  <header>
    <p role="status">{describeProgress(fileList.files)}</p>
    <Button icon={Plus} onclick={actions.chooseFiles}>{m.addFiles()}</Button>
  </header>
  <ul bind:this={list}>
    {#each fileList.files as file (file.number)}
      <FileRow
        {file}
        isSelected={file.number === fileList.selected?.number}
        onselect={() => {
          fileList.select(file.number);
        }}
        onremove={() => {
          actions.remove([file.number]);
        }}
        onkeydown={moveWithKeys}
      />
    {/each}
  </ul>
</nav>

<style>
  nav {
    display: flex;
    flex-direction: column;
    min-height: 0;
    background: var(--side);
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-3) var(--space-3) var(--space-4);
    border-bottom: 1px solid var(--rule);
  }

  header p {
    color: var(--text-muted);
    font: var(--type-small);
  }

  ul {
    overflow-y: auto;
    padding: var(--space-2);
  }
</style>
