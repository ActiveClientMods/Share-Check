<!-- The whole window. -->
<script lang="ts">
  import DropTarget from "./features/drop/DropTarget.svelte";
  import FileListView from "./features/files/FileListView.svelte";
  import FileResult from "./features/files/FileResult.svelte";
  import OpenLog from "./features/log/OpenLog.svelte";
  import StartPage from "./features/start/StartPage.svelte";
  import type { WindowState } from "./state/window-state";

  const { fileList, isDropTarget, chooseFiles, openLog }: WindowState = $props();
</script>

<div class="window">
  {#if fileList.selected}
    <div class="files">
      <FileListView {fileList} {chooseFiles} />
      <main>
        {#key fileList.selected.number}
          <FileResult file={fileList.selected} />
        {/key}
      </main>
    </div>
  {:else}
    <StartPage {chooseFiles} />
  {/if}
  <OpenLog {openLog} />
</div>
<DropTarget isOver={isDropTarget} />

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
    overflow-y: auto;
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
