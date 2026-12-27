<!-- The heading of a page, with one sentence that says what the page is for. -->
<script lang="ts">
  /** What the heading shows. */
  interface Props {
    /** The title of the page. */
    title: string;
    /** One sentence below the title. */
    summary: string;
  }

  const { title, summary }: Props = $props();
</script>

<header>
  <h1>{title}</h1>
  <p>{summary}</p>
</header>
