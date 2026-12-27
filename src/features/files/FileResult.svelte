<!-- The selected file: its name, its kind, what was checked in it, how that ended, and its pages. -->
<script lang="ts">
  import FileSearch from "@lucide/svelte/icons/file-search";
  import RotateCw from "@lucide/svelte/icons/rotate-cw";
  import Button from "../../components/Button.svelte";
  import { m } from "../../paraglide/messages";
  import type { ListedFile } from "../../state/file-list.svelte";
  import type { RevealSecret } from "../../state/window-state";
  import CheckScope from "../findings/CheckScope.svelte";
  import { FILE_KINDS } from "../findings/labels";
  import ReportDetails from "../findings/ReportDetails.svelte";
  import { Selection } from "../findings/selection.svelte";
  import PageView from "../pages/PageView.svelte";
  import CopyResult from "./CopyResult.svelte";
  import { FAILURES } from "./failures";
  import { fileState } from "./file-state";
  import { resultText } from "./result-text";

  /** What is shown. */
  interface Props {
    /** The file. */
    file: ListedFile;
    /** Reads the file from the disk and checks it once more. */
    checkAgain: () => void;
    /** Draws the page with this number. The promise has no picture when that didn't work. */
    drawPage: (page: number) => Promise<Blob | undefined>;
    /** Gets the secret with this number. */
    revealSecret: RevealSecret;
  }

  const { file, checkAgain, drawPage, revealSecret }: Props = $props();
  const { outcome } = $derived(file);
  const report = $derived(outcome?.status === "report" ? outcome.report : undefined);
  const pageCount = $derived(report?.pageCount);
  const selection = $derived(new Selection(report?.findings ?? []));
  const { text, icon: Icon, tone } = $derived(fileState(file));
</script>

<div class={["result", { "has-pages": pageCount, "is-page-open": selection.isPageOpen }]}>
  <article aria-label={file.name} aria-busy={!outcome}>
    <header>
      <div>
        <h1>{file.name}</h1>
        <p class="actions">
          <Button icon={RotateCw} onclick={checkAgain}>{m.checkAgain()}</Button>
          {#if outcome}<CopyResult write={() => resultText(file)} />{/if}
        </p>
      </div>
      <p class="facts">
        {#if report}<span>{FILE_KINDS[report.fileKind]()}</span>{/if}
        <span class={tone}><Icon size="1rem" />{text}</span>
      </p>
      {#if report}<CheckScope {report} />{/if}
      {#if pageCount}
        <p class="open-page">
          <Button
            icon={FileSearch}
            onclick={() => {
              selection.isPageOpen = true;
            }}
          >
            {m.showPage()}
          </Button>
        </p>
      {/if}
    </header>
    {#if outcome?.status === "failure"}
      <p class="failure">{FAILURES[outcome.failure]()}</p>
    {:else if report}
      <ReportDetails {report} {selection} {revealSecret} />
    {/if}
  </article>
  {#if report && pageCount}
    <PageView findings={report.findings} {pageCount} {selection} {drawPage} />
  {/if}
</div>

<style>
  .result {
    display: grid;
    grid-template-rows: minmax(0, 1fr);
    height: 100%;
  }

  article {
    container: findings / inline-size;
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    overflow-y: auto;
    padding: var(--space-6) var(--space-8) var(--space-12);
    cursor: auto;
    user-select: text;
  }

  article > :global(*) {
    width: 100%;
    max-width: 48rem;
  }

  .has-pages {
    grid-template-columns: minmax(20rem, 1fr) minmax(0, 1.1fr);
  }

  .has-pages > :global(section) {
    border-left: 1px solid var(--rule);
  }

  .open-page {
    display: none;
  }

  header {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  header div {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-4);
  }

  h1 {
    /* The button goes below before a name gets very narrow */
    flex: 1 1 12rem;
    font: var(--type-title);
    overflow-wrap: anywhere;
  }

  .actions {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-2);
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

  .info {
    color: var(--info);
  }

  .failure {
    max-width: 38rem;
  }

  /* Without room for both, either the findings or the page is shown. App.svelte names the container */
  @container result (width < 44rem) {
    article {
      padding: var(--space-4) var(--space-4) var(--space-8);
    }

    .open-page {
      display: block;
    }

    .has-pages {
      grid-template-columns: minmax(0, 1fr);
    }

    .has-pages > :global(section) {
      border-left: 0;
    }

    .has-pages:not(.is-page-open) > :global(section),
    .is-page-open article {
      display: none;
    }
  }
</style>
