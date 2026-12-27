<!-- Opens the log file, for example to send it with a question. -->
<script lang="ts">
  import { m } from "../../paraglide/messages";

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

<button type="button" onclick={open}>{m.openLog()}</button>
{#if hasFailed}
  <p role="alert">{m.openLogFailed()}</p>
{/if}
