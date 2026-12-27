<!-- Opens the log file, for example to send it with a question. -->
<script lang="ts">
  /** What it needs. */
  interface Props {
    /** Opens the log file and says whether that worked. */
    openLog: () => Promise<boolean>;
  }

  const { openLog }: Props = $props();
  let hasFailed = $state(false);

  /** Opens the log file and remembers whether that failed. */
  async function open(): Promise<void> {
    hasFailed = !(await openLog());
  }
</script>

<button type="button" onclick={open}>Open log</button>
{#if hasFailed}
  <p role="alert">The log could not be opened.</p>
{/if}
