<script lang="ts">
  // One widget with its surface. Used on the desk and, scaled down, in the previews of the hub.
  import type { WidgetInstance } from '../types';
  interface Props { widget: WidgetInstance }
  let { widget }: Props = $props();
</script>

<div style:width="{widget.w}px" style:height="{widget.h}px">{widget.kind}</div>
