<script lang="ts">
  import { onMount } from 'svelte';
  import { say, ui, type Lang, type Text } from './i18n';
  import type { Status } from './screens';

  type Item = { label: Text; note?: Text; status: Status };
  let {
    items,
    running = false,
    lang,
    live = true,
  }: { items: Item[]; running?: boolean; lang: Lang; live?: boolean } = $props();

  // In the mock-up the work goes on by itself, one step after another.
  let finished = $state(0);
  onMount(() => {
    if (!running || !live) return;
    const timer = setInterval(() => (finished += 1), 1300);
    return () => clearInterval(timer);
  });
  const shown = $derived.by(() => {
    const start = items.findIndex((i) => i.status === 'work');
    return items.map((item, i): Item => {
      if (start < 0 || i < start) return item;
      const status = i < start + finished ? 'ok' : i === start + finished ? 'work' : 'wait';
      return { ...item, status };
    });
  });
</script>

<ul>
  {#each shown as item (item.label)}
    <li class={item.status}>
      <svg viewBox="0 0 20 20" aria-hidden="true">
        {#if item.status === 'ok'}
          <circle cx="10" cy="10" r="9" class="fill" />
          <path d="M6 10.4L8.8 13L14 7.4" class="sign" />
        {:else if item.status === 'bad'}
          <circle cx="10" cy="10" r="9" class="fill" />
          <path d="M10 5.4V10.8M10 14.2V14.3" class="sign" />
        {:else if item.status === 'work'}
          <circle cx="10" cy="10" r="8" class="ring" />
          <path d="M10 2A8 8 0 0 1 18 10" class="arc" />
        {:else}
          <circle cx="10" cy="10" r="8" class="ring" />
        {/if}
      </svg>
      <span class="label">
        {say(item.label, lang)}
        {#if item.note}<small>{say(item.note, lang)}</small>{/if}
      </span>
      <span class="status">{say(ui.status[item.status], lang)}</span>
    </li>
  {/each}
</ul>

<style>
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    display: grid;
    grid-template-columns: 20px minmax(0, 1fr) auto;
    gap: 12px;
    align-items: start;
    padding: 5px 0;
  }
  svg {
    width: 20px;
    height: 20px;
    margin-top: 1px;
  }
  small {
    display: block;
    font-size: 13px;
    color: var(--soft);
  }
  .status {
    color: var(--soft);
    font-size: 13px;
    line-height: 22px;
  }
  .fill {
    fill: var(--accent);
  }
  .sign {
    fill: none;
    stroke: var(--on-accent);
    stroke-width: 2.2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .ring,
  .arc {
    fill: none;
    stroke: var(--line);
    stroke-width: 2;
  }
  .arc {
    stroke: var(--accent);
    stroke-width: 2.6;
    stroke-linecap: round;
    transform-origin: 10px 10px;
    animation: turn 1s linear infinite;
  }
  .bad .fill {
    fill: var(--alarm);
  }
  .bad .status {
    color: var(--alarm);
  }
  .wait .label {
    color: var(--soft);
  }
  @keyframes turn {
    to {
      transform: rotate(360deg);
    }
  }
</style>
