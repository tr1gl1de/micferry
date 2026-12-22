<script lang="ts">
  import { tick } from 'svelte';
  import Checks from './Checks.svelte';
  import Porthole from './Porthole.svelte';
  import { say, ui, type Lang, type Text } from './i18n';
  import { flows, screen, type Block, type FlowId, type ScreenId, type Stage } from './screens';

  interface Props {
    id: ScreenId;
    flow: FlowId;
    lang: Lang;
    theme: 'light' | 'dark';
    /** False in the overview: nothing moves and nothing can be pressed. */
    live?: boolean;
    go?: (to: string, flow?: string) => void;
    back?: () => void;
  }
  let { id, flow, lang, theme, live = true, go, back }: Props = $props();

  const uid = $props.id();
  const current = $derived(screen(id));
  const stages = $derived<Stage[]>(flows[flow].stages);
  const step = $derived(stages.indexOf(current.stage) + 1);
  const t = (text: Text) => say(text, lang);

  let picked = $state(0);
  let copied = $state(false);
  let title: HTMLElement | undefined = $state();

  const choice = $derived(
    current.blocks?.find((b): b is Extract<Block, { kind: 'choice' }> => b.kind === 'choice'),
  );

  $effect(() => {
    // A new screen: start from its first option and tell screen readers.
    void id;
    picked = 0;
    copied = false;
    if (live) void tick().then(() => title?.focus({ preventScroll: true }));
  });

  $effect(() => {
    const to = current.auto;
    if (!to || !live) return;
    const timer = setTimeout(() => go?.(to), 5400);
    return () => clearTimeout(timer);
  });

  function forward() {
    const option = choice?.options[picked];
    if (current.primary?.to) go?.(current.primary.to);
    else if (option?.to) go?.(option.to, option.flow);
  }

  function aside() {
    if (current.secondary) go?.(current.secondary.to, current.secondary.flow);
  }

  async function copy(value: string) {
    try {
      await navigator.clipboard.writeText(value);
    } catch {
      // The mock-up may run where the clipboard is not allowed.
    }
    copied = true;
    setTimeout(() => (copied = false), 2000);
  }
</script>

<section class="window {theme} {flows[flow].system}" inert={!live} {lang} aria-label="Micferry">
  <div class="bar" aria-hidden="true">
    {#if flows[flow].system === 'mac'}
      <i></i><i></i><i></i><b>Micferry</b>
    {:else}
      <b>Micferry</b>
      <svg viewBox="0 0 90 12"><path d="M4 6H14M40 1H50V11H40ZM76 1L86 11M86 1L76 11" /></svg>
    {/if}
  </div>

  <div class="page">
    {#key id}
      <div class={['content', current.mood, { live }]}>
        <header>
          <h1 tabindex="-1" bind:this={title}>{t(current.title)}</h1>
          <p>{t(current.text)}</p>
        </header>

        {#each current.blocks ?? [] as block, n (n)}
          {#if block.kind === 'choice'}
            <fieldset>
              <legend>{t(block.label)}</legend>
              {#each block.options as option, i (i)}
                <label class="option">
                  <input type="radio" name="{uid}-choice" value={i} bind:group={picked} />
                  <span>
                    {t(option.title)}
                    {#if option.note}<small>{t(option.note)}</small>{/if}
                  </span>
                </label>
              {/each}
            </fieldset>
          {:else if block.kind === 'checks'}
            <Checks items={block.items} running={block.running} {lang} {live} />
          {:else if block.kind === 'steps'}
            <ol>
              {#each block.items as item, i (i)}<li>{t(item)}</li>{/each}
            </ol>
          {:else if block.kind === 'code'}
            <div class="field">
              <span id="{uid}-{n}">{t(block.label)}</span>
              <div class="code">
                <code aria-labelledby="{uid}-{n}">{block.value}</code>
                <button type="button" class="small" onclick={() => copy(block.value)}>
                  {t(copied ? ui.copied : ui.copy)}
                </button>
              </div>
            </div>
          {:else if block.kind === 'input'}
            <label class={['field', { wrong: block.error }]}>
              {t(block.label)}
              {#if block.long}
                <textarea
                  rows="2"
                  spellcheck="false"
                  placeholder={block.placeholder}
                  aria-invalid={!!block.error}
                  value={block.value}></textarea>
              {:else}
                <input
                  type="text"
                  spellcheck="false"
                  autocomplete="off"
                  placeholder={block.placeholder}
                  aria-invalid={!!block.error}
                  value={block.value}
                />
              {/if}
              {#if block.error}<small>{t(block.error)}</small>{/if}
            </label>
          {:else if block.kind === 'select'}
            <label class="field">
              {t(block.label)}
              <select>
                {#each block.options as option, i (i)}<option>{t(option)}</option>{/each}
              </select>
              {#if block.note}<small>{t(block.note)}</small>{/if}
            </label>
          {:else if block.kind === 'note'}
            <p class="note">{t(block.text)}</p>
          {:else if block.kind === 'mic'}
            <div class="mic">
              <Porthole state={block.state} quiet={block.quiet} {lang} {live} />
            </div>
          {/if}
        {/each}

        {#if current.details}
          <details>
            <summary>{t(ui.details)}</summary>
            <p>{t(current.details)}</p>
          </details>
        {/if}
      </div>
    {/key}
  </div>

  <footer>
    <div class="progress">
      <span>
        {t(ui.step).replace('{n}', String(step)).replace('{m}', String(stages.length))}
      </span>
      <div aria-hidden="true">
        {#each stages as stage, i (stage)}<i class={{ past: i < step }}></i>{/each}
      </div>
    </div>
    <div class="buttons">
      {#if back}<button type="button" class="plain" onclick={back}>{t(ui.back)}</button>{/if}
      <span class="gap"></span>
      {#if current.secondary}
        <button type="button" class="plain" onclick={aside}>
          {t(current.secondary.label)}
        </button>
      {/if}
      {#if current.primary}
        <button type="button" class="main" onclick={forward}>{t(current.primary.label)}</button>
      {/if}
    </div>
  </footer>
</section>

<style>
  .window {
    width: 560px;
    height: 640px;
    max-width: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    background: var(--ground);
    color: var(--ink);
    border-radius: 12px;
    box-shadow:
      0 0 0 1px color-mix(in srgb, var(--ink) 14%, transparent),
      0 24px 56px rgb(9 22 56 / 0.28);
  }
  .windows {
    border-radius: 8px;
  }
  .bar {
    flex: none;
    height: 40px;
    padding: 0 16px;
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    position: relative;
  }
  .bar b {
    font-weight: 600;
  }
  .bar i {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: var(--line);
  }
  .mac .bar b {
    position: absolute;
    left: 0;
    right: 0;
    text-align: center;
  }
  .windows .bar {
    justify-content: space-between;
  }
  .bar svg {
    width: 90px;
    fill: none;
    stroke: var(--soft);
  }

  .page {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 8px 40px 16px;
  }
  .content {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }
  .content.live {
    animation: enter 200ms ease-out;
  }
  @keyframes enter {
    from {
      opacity: 0;
      transform: translateX(8px);
    }
  }
  h1 {
    margin: 0 0 8px;
    font-size: 26px;
    line-height: 1.2;
    font-weight: 650;
    letter-spacing: -0.015em;
    text-wrap: balance;
    outline: none;
  }
  header p {
    margin: 0;
    font-size: 16px;
    color: var(--soft);
  }
  .error h1 {
    color: var(--alarm);
  }
  small {
    display: block;
    font-size: 13px;
    color: var(--soft);
  }

  fieldset {
    border: 0;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 8px;
  }
  legend {
    position: absolute;
    clip-path: inset(50%);
    width: 1px;
    height: 1px;
    overflow: hidden;
  }
  .option {
    display: grid;
    grid-template-columns: 20px minmax(0, 1fr);
    gap: 12px;
    align-items: center;
    min-height: 48px;
    padding: 8px 16px;
    border-radius: 8px;
    background: var(--sunken);
    box-shadow: inset 0 0 0 1px transparent;
    cursor: pointer;
    transition: box-shadow 150ms;
  }
  .option:has(:checked) {
    box-shadow: inset 0 0 0 2px var(--accent);
  }
  .option:has(:focus-visible) {
    outline: 3px solid color-mix(in srgb, var(--accent) 60%, transparent);
    outline-offset: 2px;
  }
  .option input {
    width: 18px;
    height: 18px;
    margin: 0;
    accent-color: var(--accent);
    outline: none;
  }

  ol {
    margin: 0;
    padding: 0;
    list-style: none;
    counter-reset: step;
    display: grid;
    gap: 12px;
  }
  ol li {
    counter-increment: step;
    display: grid;
    grid-template-columns: 28px minmax(0, 1fr);
    gap: 12px;
    align-items: start;
    line-height: 1.5;
  }
  ol li::before {
    content: counter(step);
    width: 28px;
    height: 28px;
    margin-top: -3px;
    display: grid;
    place-items: center;
    border-radius: 50%;
    background: var(--sunken);
    font-weight: 600;
    font-size: 14px;
  }

  .field {
    display: grid;
    gap: 6px;
    font-weight: 600;
    font-size: 14px;
  }
  .field small,
  .field input,
  .field textarea,
  .field select,
  .field code {
    font-weight: 400;
  }
  .field input,
  .field textarea,
  .field select {
    width: 100%;
    min-height: 40px;
    padding: 8px 12px;
    border: 1px solid var(--soft);
    border-radius: 8px;
    background: var(--ground);
    font-size: 15px;
  }
  textarea {
    resize: none;
    display: block;
  }
  .wrong input,
  .wrong textarea {
    border: 2px solid var(--alarm);
  }
  .wrong small {
    color: var(--alarm);
  }
  .code {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 12px;
    align-items: center;
    padding: 8px 8px 8px 16px;
    border-radius: 8px;
    background: var(--sunken);
  }
  code {
    font:
      14px/1.5 ui-monospace,
      Menlo,
      Consolas,
      monospace;
    overflow-wrap: anywhere;
    user-select: all;
  }
  .note {
    margin: 0;
    padding: 12px 16px;
    border-radius: 8px;
    background: var(--sunken);
  }
  .mic {
    padding: 8px 0;
  }
  details {
    font-size: 14px;
    color: var(--soft);
  }
  summary {
    width: fit-content;
    cursor: pointer;
    color: var(--accent);
    padding: 4px 0;
  }
  details p {
    margin: 4px 0 0;
    overflow-wrap: anywhere;
  }

  footer {
    flex: none;
    padding: 16px 40px 24px;
    display: grid;
    gap: 16px;
  }
  .progress {
    display: grid;
    gap: 6px;
    font-size: 13px;
    color: var(--soft);
  }
  .progress div {
    display: flex;
    gap: 4px;
  }
  .progress i {
    flex: 1;
    height: 4px;
    border-radius: 2px;
    background: var(--line);
    transition: background 200ms;
  }
  .progress .past {
    background: var(--accent);
  }
  .buttons {
    display: flex;
    gap: 8px;
    min-height: 44px;
  }
  .gap {
    flex: 1;
  }
  button {
    border: 0;
    border-radius: 8px;
    min-height: 44px;
    padding: 8px 20px;
    font-weight: 600;
    cursor: pointer;
    transition: background 150ms;
  }
  .main {
    background: var(--accent);
    color: var(--on-accent);
  }
  .main:hover {
    background: var(--accent-hover);
  }
  .plain,
  .small {
    background: transparent;
    color: var(--accent);
    padding-inline: 12px;
  }
  .small {
    min-height: 36px;
    font-size: 14px;
  }
  .plain:hover,
  .small:hover {
    background: color-mix(in srgb, var(--accent) 12%, transparent);
  }
  .plain:first-child {
    margin-left: -12px;
  }
  @media (max-width: 600px) {
    .page,
    footer {
      padding-inline: 20px;
    }
    .buttons {
      flex-wrap: wrap;
    }
  }
</style>
