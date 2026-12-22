<script lang="ts">
  import { onMount } from 'svelte';
  import { say, ui, type Lang } from './i18n';
  import type { MicState } from './screens';

  interface Props {
    state: MicState;
    lang: Lang;
    live?: boolean;
    /** Without the text below. */
    quiet?: boolean;
    /** Real loudness from 0 to 1. Without it the mock-up pretends. */
    loudness?: number;
  }
  let { state: mode, lang, live = true, quiet = false, loudness }: Props = $props();

  // How high the voice lifts the water: 0 is calm, 1 is loud.
  let pretended = $state(0);
  const level = $derived(loudness ?? pretended);
  const heard = $derived(mode === 'ready' || mode === 'recording');
  const shown = $derived(heard ? (live ? level : 0.55) : 0);

  // Pretends to be a person who says a few words and pauses.
  onMount(() => {
    if (!live || loudness !== undefined) return;
    const calm = matchMedia('(prefers-reduced-motion: reduce)');
    let time = 0;
    const timer = setInterval(() => {
      time += 0.1;
      const phrase = Math.max(0, Math.sin(time * 1.1) + 0.35);
      const voice = Math.min(1, phrase * (0.55 + 0.45 * Math.abs(Math.sin(time * 5.3))));
      pretended = calm.matches ? Math.round(voice * 2) / 2 : voice;
    }, 100);
    return () => clearInterval(timer);
  });

  const wave =
    'M-160 0Q-140 -8 -120 0T-80 0T-40 0T0 0T40 0T80 0T120 0T160 0T200 0T240 0T280 0T320 0V160H-160Z';
</script>

<figure class={[mode, { live }]}>
  <svg viewBox="0 0 160 160" aria-hidden="true">
    <defs>
      <clipPath id="glass"><circle cx="80" cy="80" r="74" /></clipPath>
    </defs>
    <circle class="glass" cx="80" cy="80" r="74" />
    <g clip-path="url(#glass)">
      <g class="lift" style:transform="translateY({104 - shown * 14}px)">
        <path class="wave far" d={wave} />
      </g>
      <g class="lift" style:transform="translateY({24 - shown * 14}px)">
        <g class="ferry">
          <rect class="capsule" x="66" y="12" width="28" height="54" rx="14" />
          <path
            class="hull"
            d="M36 52H58V58A22 22 0 0 0 102 58V52H124C122 75 104 89 80 89S38 75 36 52Z"
          />
        </g>
      </g>
      <g class="lift" style:transform="translateY({112 - shown * 14}px)">
        <path class="wave near" d={wave} />
      </g>
    </g>
    <circle class="rim" cx="80" cy="80" r="75" />
  </svg>
  {#if !quiet}<figcaption role="status">{say(ui.mic[mode], lang)}</figcaption>{/if}
</figure>

<style>
  figure {
    margin: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
  }
  svg {
    width: 176px;
    height: 176px;
  }
  figcaption {
    font-size: 17px;
    font-weight: 600;
  }
  .glass {
    fill: var(--sunken);
  }
  .rim {
    fill: none;
    stroke: var(--accent);
    stroke-width: 5;
    transition: stroke 200ms;
  }
  .capsule {
    fill: var(--voice);
    transition: fill 200ms;
  }
  .hull {
    fill: var(--hull);
  }
  .wave {
    fill: var(--water);
  }
  .far {
    opacity: 0.55;
  }
  .lift {
    transition: transform 150ms ease-out;
  }
  .live .near {
    animation: drift 5s linear infinite;
  }
  .live .far {
    animation: drift 8s linear infinite reverse;
  }
  .live .ferry {
    animation: rock 4s ease-in-out infinite;
    transform-origin: 80px 80px;
  }
  .recording .rim {
    stroke: var(--voice);
    stroke-width: 9;
  }
  .off .rim,
  .connecting .rim {
    stroke: var(--line);
  }
  .off .capsule,
  .connecting .capsule,
  .error .capsule {
    fill: none;
    stroke: var(--soft);
    stroke-width: 5;
  }
  .error .rim {
    stroke: var(--alarm);
  }
  .error figcaption {
    color: var(--alarm);
  }
  @keyframes drift {
    to {
      transform: translateX(-80px);
    }
  }
  @keyframes rock {
    0%,
    100% {
      transform: rotate(-3deg);
    }
    50% {
      transform: rotate(3deg);
    }
  }
</style>
