<script lang="ts">
  // A small picture of a piece to wear, a bed or a toy. Clothes are small, so it only shows the part of the
  // animal that wears them.
  import { buildFor } from '$lib/companion/rig/builds';
  import { poseRig } from '$lib/companion/rig/poses';
  import { skinDef } from '$lib/companion/skins';
  import type { DrawnToy } from '$lib/companion/toys/ball';
  import Plaything from '$lib/companion/toys/Plaything.svelte';
  import type { CompanionBed, CompanionToy, Wear } from '$lib/types';
  import Dressed from './Dressed.svelte';

  type Props = { skin: string; wear: Wear; part: 'head' | 'face' | 'neck' | 'bed'; bed?: CompanionBed; toy?: undefined } | { toy: CompanionToy; skin?: undefined };
  let props: Props = $props();

  const BOX = 84;
  /** Around the middle of the picture. */
  const TOYS: Record<CompanionToy, DrawnToy> = {
    yarn: { kind: 'yarn', x: 4, y: 0, r: 21, turn: 20, air: false, thread: 'M0 18.5Q-14 23 -24 20T-41 21' },
    tennis: { kind: 'tennis', x: 0, y: 2, r: 21, turn: 24, air: false },
    mouse: { kind: 'mouse', x: 2, y: 4, r: 22, turn: 0, air: false, key: 20 },
  };
  const views = $derived.by(() => {
    const sit = poseRig('sit', buildFor(skinDef(props.skin ?? '')));
    return {
      /** Size of the animal and the point in the middle of the picture, in its own units. */
      head: { size: 148, x: sit.headX, y: sit.headY - 14 }, face: { size: 148, x: sit.headX, y: sit.headY - 5 }, neck: { size: 126, x: sit.headX, y: sit.headY + 17 },
      bed: { size: 72, x: 0, y: -42 },
      // Wider than the head.
      headset: { size: 112, x: sit.headX, y: sit.headY - 4 },
    };
  });
</script>

<span class="still" aria-hidden="true" style:max-width="{BOX}px" style:height="{BOX}px">
  {#if props.toy}
    <!-- Their own place is the left upper corner. -->
    <span class="toy"><Plaything {...TOYS[props.toy]} /></span>
  {:else}
    {const view = $derived(views[props.part === 'head' && props.wear.head === 'headset' ? 'headset' : props.part])}
    <span style:left="calc(50% - {((view.x + 100) * view.size) / 200}px)" style:top="{BOX / 2 - ((view.y + 188) * view.size) / 200}px">
      <Dressed skin={props.skin} wear={props.wear} bed={props.bed} pose={props.part === 'bed' ? 'sleep' : 'sit'} size={view.size} />
    </span>
  {/if}
</span>

<style>
  .still { position: relative; display: block; width: 100%; overflow: hidden; border-radius: 12px; background: rgb(var(--text-rgb) / 0.06); }
  .still > span { position: absolute; }
  .still > .toy { left: 50%; top: 50%; }
</style>
