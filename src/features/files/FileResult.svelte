<!-- The name of a file and how its check ended. -->
<script lang="ts">
  import ReportDetails from "../findings/ReportDetails.svelte";
  import { FAILURES } from "./failures";
  import { m } from "../../paraglide/messages";
  import type { ListedFile } from "../../state/file-list.svelte";

  /** What is shown. */
  interface Props {
    /** The file. */
    file: ListedFile;
  }

  const { file }: Props = $props();
</script>

<article aria-label={file.name} aria-busy={!file.outcome}>
  <h2>{file.name}</h2>
  {#if !file.outcome}
    <p>{m.checking()}</p>
  {:else if file.outcome.status === "failure"}
    <p>{FAILURES[file.outcome.failure]()}</p>
  {:else}
    <ReportDetails report={file.outcome.report} />
  {/if}
</article>
