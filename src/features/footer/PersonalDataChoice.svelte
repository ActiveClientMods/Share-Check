<!-- Switches the search for data about people in logs on or off. -->
<script lang="ts">
  import { m } from "../../paraglide/messages";

  /** What it needs. */
  interface Props {
    /** Whether the search is on. */
    isOn: boolean;
    /** Switches it. Logs in the list are checked again. */
    choose: (isOn: boolean) => void;
  }

  const { isOn, choose }: Props = $props();
</script>

<label title={m.searchPersonalDataExplanation()}>
  <input
    type="checkbox"
    checked={isOn}
    onchange={(event) => {
      choose(event.currentTarget.checked);
    }}
  />
  {m.searchPersonalData()}
</label>

<style>
  label {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-1);
    border-radius: var(--radius-inner);
    color: var(--text-muted);
  }

  label:hover {
    background: var(--hover);
  }

  input {
    width: 1rem;
    height: 1rem;
    margin: 0;
    accent-color: var(--action);
  }
</style>
