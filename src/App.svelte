<!-- The whole window. -->
<script lang="ts">
  import PageHeading from "./components/PageHeading.svelte";
  import FileResult from "./features/files/FileResult.svelte";
  import OpenLog from "./features/log/OpenLog.svelte";
  import type { FileList } from "./state/file-list.svelte";

  /** What the window shows. */
  interface Props {
    /** The files the user added. */
    fileList: FileList;
    /** Opens the log file and says whether that worked. */
    openLog: () => Promise<boolean>;
  }

  const { fileList, openLog }: Props = $props();
</script>

<main>
  <PageHeading title="Share Check" summary="Shows what a file would reveal before you send it." />
  {#if fileList.files.length > 0}
    <ul aria-label="Files">
      {#each fileList.files as file (file.number)}
        <li><FileResult {file} /></li>
      {/each}
    </ul>
  {:else}
    <p>Drop files here.</p>
  {/if}
  <OpenLog {openLog} />
</main>
