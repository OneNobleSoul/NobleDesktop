<script lang="ts">
  import type { PanelProps } from '../panel';

  let { hide }: PanelProps = $props();
</script>

<button onclick={hide}>…</button>
