<script lang="ts">
  // Draws one companion. Movement and behaviour live in brain.ts.
  import type { Pose } from './skins';

  interface Props {
    skin: string;
    pose?: Pose;
    facing?: 'left' | 'right';
    /** Height in px. */
    size?: number;
    /** Direction of the eyes, -1..1 each. */
    gaze?: { x: number; y: number };
    /** False draws a still, for thumbnails. */
    animated?: boolean;
  }
  let { skin, pose = 'sit', facing = 'right', size = 96, gaze = { x: 0, y: 0 }, animated = true }: Props = $props();
</script>

<svg width={size} height={size} viewBox="0 0 100 100" role="img" aria-label={skin} data-pose={pose} data-facing={facing} data-animated={animated}>
  <circle cx={50 + gaze.x} cy={50 + gaze.y} r="30" fill="currentColor" />
</svg>
