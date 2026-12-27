<!-- A page of the file as a picture, with a frame around each thing that was found on it. -->
<script lang="ts">
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import ChevronLeft from "@lucide/svelte/icons/chevron-left";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import ZoomIn from "@lucide/svelte/icons/zoom-in";
  import ZoomOut from "@lucide/svelte/icons/zoom-out";
  import type { Finding } from "../../backend/generated/Finding";
  import Button from "../../components/Button.svelte";
  import IconButton from "../../components/IconButton.svelte";
  import { m } from "../../paraglide/messages";
  import type { Selection } from "../findings/selection.svelte";
  import FindingFrame from "./FindingFrame.svelte";

  /** What it needs. */
  interface Props {
    /** The findings of the file. */
    findings: readonly Finding[];
    /** How many pages the file has. */
    pageCount: number;
    /** Which page and which finding are shown. */
    selection: Selection;
    /** Draws the page with this number. The promise has no picture when that didn't work. */
    drawPage: (page: number) => Promise<Blob | undefined>;
  }

  const { findings, pageCount, selection, drawPage }: Props = $props();
  const page = $derived(Math.min(selection.page, pageCount));
  const onPage = $derived(findings.filter(({ place }) => place.kind === "page" && place.page === page));

  /** Where the browser finds the picture, `failed`, or nothing while it is drawn. */
  let picture = $state<string>();
  let isLarge = $state(false);
  let sheet = $state<HTMLElement>();

  $effect(() => {
    let isWanted = true;
    let address: string | undefined;
    void drawPage(page).then((file) => {
      if (!isWanted) return;
      address = file && URL.createObjectURL(file);
      picture = address ?? "failed";
    });
    return () => {
      isWanted = false;
      picture = undefined;
      if (address) URL.revokeObjectURL(address);
    };
  });

  /** Moves the frame of the selected finding into view. */
  function showSelected(): void {
    sheet?.querySelector("[aria-pressed=true]")?.scrollIntoView({ block: "center", inline: "center" });
  }

  $effect(() => {
    if (selection.finding && picture) showSelected();
  });
</script>

<section aria-label={m.pages()}>
  <header>
    <span class="back">
      <Button
        icon={ArrowLeft}
        onclick={() => {
          selection.isPageOpen = false;
        }}
      >
        {m.backToFindings()}
      </Button>
    </span>
    <IconButton
      icon={ChevronLeft}
      label={m.previousPage()}
      isDisabled={page <= 1}
      onclick={() => {
        selection.showPage(page - 1);
      }}
    />
    <p role="status">{m.pageOf({ page, pageCount })}</p>
    <IconButton
      icon={ChevronRight}
      label={m.nextPage()}
      isDisabled={page >= pageCount}
      onclick={() => {
        selection.showPage(page + 1);
      }}
    />
    <span class="zoom">
      <IconButton
        icon={isLarge ? ZoomOut : ZoomIn}
        label={isLarge ? m.fitToWidth() : m.enlarge()}
        onclick={() => {
          isLarge = !isLarge;
        }}
      />
    </span>
  </header>
  <!-- A page that is larger than its place can be scrolled with the keyboard -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="desk" role="group" aria-label={m.pageOf({ page, pageCount })} tabindex="0">
    {#if picture === "failed"}
      <p class="failure">{m.pageFailed()}</p>
    {:else if picture}
      <div bind:this={sheet} class={["sheet", { "is-large": isLarge }]}>
        <img src={picture} alt={m.pictureOfPage({ page })} onload={showSelected} />
        {#each onPage as finding, index (index)}
          <FindingFrame
            {finding}
            isSelected={finding === selection.finding}
            onselect={() => {
              selection.showFinding(finding);
            }}
          />
        {/each}
      </div>
    {:else}
      <p class="drawing">{m.drawingPage()}</p>
    {/if}
  </div>
</section>

<style>
  section {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    min-height: 0;
    background: var(--side);
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    padding: var(--space-3) var(--space-4);
    border-bottom: 1px solid var(--rule);
  }

  header p {
    color: var(--text-muted);
  }

  .back {
    display: none;
  }

  .zoom {
    margin-inline-start: auto;
  }

  .desk {
    overflow: auto;
    padding: var(--space-4);
  }

  .desk:focus-visible {
    outline-offset: -2px;
  }

  /* The paper is white in both modes, so its frames always have the colours for light */
  .sheet {
    position: relative;
    color-scheme: light;
    box-shadow: 0 0 0 1px var(--rule);
  }

  .is-large {
    width: 220%;
  }

  img {
    display: block;
    width: 100%;
  }

  .failure,
  .drawing {
    color: var(--text-muted);
  }

  @container result (width < 44rem) {
    .back {
      display: block;
      margin-inline-end: var(--space-2);
    }
  }
</style>
