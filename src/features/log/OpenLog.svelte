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

<footer>
  {#if hasFailed}<p role="alert">{m.openLogFailed()}</p>{/if}
  <button type="button" onclick={open}>{m.openLog()}</button>
</footer>

<style>
  footer {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-3);
    padding: var(--space-1) var(--space-3);
    border-top: 1px solid var(--rule);
    background: var(--side);
    font: var(--type-small);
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
