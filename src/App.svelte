<!-- The whole window. -->
<script lang="ts">
  import PageHeading from "./components/PageHeading.svelte";
  import FileResult from "./features/files/FileResult.svelte";
  import OpenLog from "./features/log/OpenLog.svelte";
  import { m } from "./paraglide/messages";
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
  <PageHeading title="Share Check" summary={m.summary()} />
  {#if fileList.files.length > 0}
    <ul aria-label={m.files()}>
      {#each fileList.files as file (file.number)}
        <li><FileResult {file} /></li>
      {/each}
    </ul>
  {:else}
    <p>{m.dropHere()}</p>
  {/if}
  <OpenLog {openLog} />
</main>
