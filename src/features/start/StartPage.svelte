<!-- The window before any file was added. -->
<script lang="ts">
  import FilePlus from "@lucide/svelte/icons/file-plus";
  import logo from "../../../assets/logo.svg?no-inline";
  import Button from "../../components/Button.svelte";
  import { m } from "../../paraglide/messages";

  /** What it needs. */
  interface Props {
    /** Lets the user choose files. */
    chooseFiles: () => void;
  }

  const { chooseFiles }: Props = $props();
</script>

<main>
  <img src={logo} alt="Share Check" />
  <h1>{m.summary()}</h1>
  <p>{m.startExplanation()}</p>
  <div>
    <Button look="primary" icon={FilePlus} onclick={chooseFiles}>{m.chooseFiles()}</Button>
    <span>{m.orDrop()}</span>
  </div>
</main>

<style>
  main {
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: var(--space-3);
    max-width: 34rem;
    margin: 0 auto;
    padding: var(--space-8) var(--space-6);
  }

  img {
    align-self: flex-start;
    width: var(--logo);
    /* The page inside the picture lines up with the text */
    margin-inline-start: calc(var(--logo) * -8 / 48);
    margin-block-end: var(--space-3);
  }

  h1 {
    font: var(--type-title);
    text-wrap: balance;
  }

  p,
  span {
    color: var(--text-muted);
  }

  div {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3) var(--space-4);
    margin-top: var(--space-6);
  }
</style>
