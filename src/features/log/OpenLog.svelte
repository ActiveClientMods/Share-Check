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

<div>
  {#if hasFailed}<p role="alert">{m.openLogFailed()}</p>{/if}
  <button type="button" onclick={open}>{m.openLog()}</button>
</div>

<style>
  div {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  button {
    padding: var(--space-1);
    border: 0;
    border-radius: var(--radius-inner);
    background: none;
    color: var(--text-muted);
    font: inherit;
  }

  button:hover {
    color: var(--text);
    text-decoration: underline;
  }

  p {
    color: var(--danger);
  }
</style>
