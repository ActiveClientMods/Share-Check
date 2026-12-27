<!-- The whole window. -->
<script lang="ts">
  import { tick } from "svelte";
  import type { OpenMenu } from "./components/menu";
  import Menu from "./components/Menu.svelte";
  import DropTarget from "./features/drop/DropTarget.svelte";
  import { fileMenu } from "./features/files/file-menu";
  import FileListView from "./features/files/FileListView.svelte";
  import FileResult from "./features/files/FileResult.svelte";
  import WindowFooter from "./features/footer/WindowFooter.svelte";
  import StartPage from "./features/start/StartPage.svelte";
  import type { FileActions, WindowState } from "./state/window-state";

  const { fileList, isDropTarget, actions, language, personalDataSearch, searchPersonalData, openLog }: WindowState =
    $props();
  let menu = $state.raw<OpenMenu>();

  /** The number of the shown file. */
  const number = $derived(fileList.selected?.number);
  const fileActions: FileActions = $derived({
    ...actions,
    remove: (numbers: readonly number[]) => void removeFiles(numbers),
  });

  $effect(() => {
    document.documentElement.lang = language.locale;
  });

  /**
   * Takes files off the list. The focus was on something that is gone now, so it moves to the file
   * that is shown next, or to the main button of the empty window.
   *
   * @param numbers - The numbers of the files.
   * @returns A promise that is done when the focus moved.
   */
  async function removeFiles(numbers: readonly number[]): Promise<void> {
    actions.remove(numbers);
    await tick();
    document.querySelector<HTMLElement>("nav [aria-current=true], main button")?.focus();
  }

  /**
   * Opens a menu for what was clicked, instead of the menu of the browser that shows the window.
   *
   * @param event - The click with the right button, or the menu key.
   */
  function openMenu(event: MouseEvent): void {
    event.preventDefault();
    const clicked = event.target instanceof Element ? event.target : document.body;
    if (clicked.closest("[role=menu]")) return;
    const isFile = clicked.closest("nav li, main") !== null;
    const text = isFile ? (getSelection()?.toString() ?? "") : "";
    const groups = fileMenu({ isFile, text }, fileList, fileActions);
    menu = groups.length > 0 ? { groups, left: event.clientX, top: event.clientY } : undefined;
  }

  /**
   * Checks all files again on F5 and Ctrl+R. The browser would load the window itself again, and the
   * list would be lost.
   *
   * @param event - The pressed key.
   */
  function checkAgainWithKeys(event: KeyboardEvent): void {
    const isRefresh = event.key === "F5" || (event.ctrlKey && event.key.toLowerCase() === "r");
    if (!isRefresh) return;
    event.preventDefault();
    actions.checkAgain(fileList.files.map((file) => file.number));
  }
</script>

<svelte:window oncontextmenu={openMenu} onkeydown={checkAgainWithKeys} />

<div class="window">
  {#if fileList.selected && number !== undefined}
    <div class="files">
      <FileListView {fileList} actions={fileActions} />
      <main>
        {#key number}
          <FileResult
            file={fileList.selected}
            checkAgain={() => {
              actions.checkAgain([number]);
            }}
            drawPage={(page: number) => actions.drawPage(number, page)}
            revealSecret={(secret: number) => actions.revealSecret(number, secret)}
          />
        {/key}
      </main>
    </div>
  {:else}
    <StartPage chooseFiles={actions.chooseFiles} />
  {/if}
  <WindowFooter {language} isSearchOn={personalDataSearch.isOn} {searchPersonalData} {openLog} />
</div>
<DropTarget isOver={isDropTarget} />
{#if menu}
  {#key menu}
    <Menu
      {menu}
      onclose={() => {
        menu = undefined;
      }}
    />
  {/key}
{/if}

<style>
  .window {
    display: grid;
    grid-template-rows: minmax(0, 1fr) auto;
    height: 100vh;
  }

  .files {
    display: grid;
    grid-template-columns: 17rem minmax(0, 1fr);
  }

  main {
    container: result / inline-size;
    min-height: 0;
    border-left: 1px solid var(--rule);
  }

  @media (width < 45rem) {
    .files {
      grid-template-rows: minmax(0, 1fr) minmax(0, 2fr);
      grid-template-columns: minmax(0, 1fr);
    }

    main {
      border-top: 1px solid var(--rule);
      border-left: 0;
    }
  }
</style>
