<!-- A secret. It is masked until the user wants to see it, and again when the file is left. -->
<script lang="ts">
  import Eye from "@lucide/svelte/icons/eye";
  import EyeOff from "@lucide/svelte/icons/eye-off";
  import IconButton from "../../components/IconButton.svelte";
  import { m } from "../../paraglide/messages";

  /** What it needs. */
  interface Props {
    /** How the file calls it, or whose it is. */
    name: string | null;
    /** What is shown until the user wants to see it. */
    masked: string;
    /** Gets the secret. There is none when the file was checked again meanwhile. */
    reveal: () => Promise<string | undefined>;
  }

  const { name, masked, reveal }: Props = $props();
  let secret = $state<string>();

  /**
   * Shows the secret, or hides it again.
   *
   * @returns A promise that is done when it is shown or hidden.
   */
  async function toggle(): Promise<void> {
    secret = secret === undefined ? await reveal() : undefined;
  }
</script>

<div>
  <span>
    <q aria-live="polite">{secret ?? masked}</q>
    {#if name}<small>{name}</small>{/if}
  </span>
  <IconButton
    icon={secret === undefined ? Eye : EyeOff}
    label={secret === undefined ? m.showSecret() : m.hideSecret()}
    onclick={() => void toggle()}
  />
</div>

<style>
  div {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-2);
  }

  span {
    min-width: 0;
    padding: var(--space-1) 0;
    overflow-wrap: anywhere;
  }

  q {
    font: var(--type-file);
    quotes: none;
    /* Private keys have several lines */
    white-space: pre-line;
  }

  small {
    display: block;
    color: var(--text-muted);
    font: var(--type-small);
  }
</style>
