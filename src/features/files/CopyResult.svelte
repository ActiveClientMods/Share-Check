<!-- Copies the result of a file as text and shows a check mark for a moment. -->
<script lang="ts">
  import Check from "@lucide/svelte/icons/check";
  import Copy from "@lucide/svelte/icons/copy";
  import IconButton from "../../components/IconButton.svelte";
  import { m } from "../../paraglide/messages";

  /** What it needs. */
  interface Props {
    /** Writes the result as text. */
    write: () => string;
  }

  const { write }: Props = $props();

  /** How long it shows that the result was copied, in milliseconds. */
  const SHOWN = 2000;

  let isCopied = $state(false);

  $effect(() => {
    if (!isCopied) return;
    const timer = setTimeout(() => {
      isCopied = false;
    }, SHOWN);
    return () => {
      clearTimeout(timer);
    };
  });

  /**
   * Copies the result.
   *
   * @returns A promise that is done when it is in the clipboard.
   */
  async function copy(): Promise<void> {
    await navigator.clipboard.writeText(write());
    isCopied = true;
  }
</script>

<span role="status">{isCopied ? m.resultCopied() : ""}</span>
<IconButton icon={isCopied ? Check : Copy} label={m.copyResult()} onclick={() => void copy()} />

<style>
  /* The check mark says it to the eye. A word would push the buttons aside */
  span {
    position: absolute;
    overflow: hidden;
    width: 1px;
    height: 1px;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
