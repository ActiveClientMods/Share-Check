<!-- The selected file: its name, its kind, what was checked in it and how that ended. -->
<script lang="ts">
  import type { ListedFile } from "../../state/file-list.svelte";
  import CheckScope from "../findings/CheckScope.svelte";
  import { FILE_KINDS } from "../findings/labels";
  import ReportDetails from "../findings/ReportDetails.svelte";
  import { FAILURES } from "./failures";
  import { fileState } from "./file-state";

  /** What is shown. */
  interface Props {
    /** The file. */
    file: ListedFile;
  }

  const { file }: Props = $props();
  const { outcome } = $derived(file);
  const { text, icon: Icon, tone } = $derived(fileState(file));
</script>

<article aria-label={file.name} aria-busy={!outcome}>
  <header>
    <h1>{file.name}</h1>
    <p class="facts">
      {#if outcome?.status === "report"}<span>{FILE_KINDS[outcome.report.fileKind]()}</span>{/if}
      <span class={tone}><Icon size="1rem" />{text}</span>
    </p>
    {#if outcome?.status === "report"}<CheckScope report={outcome.report} />{/if}
  </header>
  {#if outcome?.status === "failure"}
    <p class="failure">{FAILURES[outcome.failure]()}</p>
  {:else if outcome}
    <ReportDetails report={outcome.report} />
  {/if}
</article>

<style>
  article {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    max-width: 52rem;
    padding: var(--space-6) var(--space-8) var(--space-12);
  }

  header {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  h1 {
    font: var(--type-title);
    overflow-wrap: anywhere;
  }

  .facts,
  .facts span {
    display: flex;
    align-items: center;
    gap: var(--space-1) var(--space-2);
  }

  .facts {
    flex-wrap: wrap;
    column-gap: var(--space-4);
    color: var(--text-muted);
  }

  .danger {
    color: var(--danger);
  }

  .warning {
    color: var(--warning);
  }

  .failure {
    max-width: 38rem;
  }

  @media (width < 45rem) {
    article {
      padding: var(--space-4) var(--space-4) var(--space-8);
    }
  }
</style>
