<script lang="ts">
  import { onMount, tick, untrack } from 'svelte';
  import { backend, type Fault, type Mic, type Snapshot } from './lib/backend';
  import { languages, say, ui, type Lang, type Text } from './lib/i18n';
  import Porthole from './lib/Porthole.svelte';
  import type { MicState } from './lib/screens';
  import { needsLogin, words } from './lib/words';

  let now = $state<Snapshot>();
  let loudness = $state(0);
  let computers = $state<string[]>([]);
  let mics = $state<Mic[]>([]);
  let choosing = $state(false);
  /** A name from the list, or an empty string for the field below it. */
  let picked = $state('');
  let typed = $state('');
  let failure = $state<Text | string>();
  /** A password or another answer. Forgotten as soon as it is sent. */
  let secret = $state('');
  let copied = $state(false);
  let removing = $state(false);
  let dark = $state(false);
  let title: HTMLElement | undefined = $state();

  const lang = $derived<Lang>(now?.settings.language ?? 'en');
  const host = $derived(now?.settings.host ?? '');
  const view = $derived(now?.view);
  const t = (text: Text) => say(text, lang).replaceAll('{host}', host);

  const chooses = $derived(choosing || !host);
  const micFails = $derived(!!view && (view.micSilent || !!view.micProblem));
  const phase = $derived(view?.phase ?? 'off');
  const problem = $derived(phase === 'problem' ? view?.problem : null);

  /** Some problems are just the next step. */
  const fault = $derived(
    !!problem && problem.kind !== 'missingPackages' && problem.kind !== 'hostKeyUnknown',
  );

  const ask = $derived(now?.ask);
  const busy = $derived(now?.busy);
  /** This screen waits for a password or another answer. */
  const asks = $derived(
    !chooses && (ask ? ask.kind !== 'newServer' : !busy && problem?.kind === 'missingPackages'),
  );

  const shown = $derived.by(() => {
    if (chooses)
      return {
        title: words.choose.title,
        text: computers.length ? words.choose.found : words.choose.none,
      };
    if (ask) return words.ask[ask.kind];
    if (busy) return words.busy[busy];
    if (micFails) return words.mic.silent;
    if (view?.testing) return words.mic.testing;
    if (problem) return words.problem[problem.kind];
    return words.phase[phase === 'problem' ? 'off' : phase];
  });
  const porthole = $derived.by<MicState>(() => {
    if (ask || busy) return 'connecting';
    if (micFails) return 'error';
    if (view?.testing) return 'ready';
    switch (phase) {
      case 'recording':
        return 'recording';
      case 'ready':
        return 'done';
      case 'problem':
        return fault ? 'error' : 'connecting';
      case 'off':
        return 'off';
      default:
        return 'connecting';
    }
  });
  /** Loud speech is about 0.2; quiet speech should be visible too. */
  const height = $derived(
    Math.min(1, Math.max(0, (20 * Math.log10(Math.max(loudness, 1e-6)) + 55) / 45)),
  );
  const technical = $derived(
    [view?.problem?.kind === 'missingPackages' ? '' : view?.problem?.detail, view?.micProblem]
      .filter(Boolean)
      .join('\n'),
  );

  onMount(() => {
    const scheme = matchMedia('(prefers-color-scheme: dark)');
    dark = scheme.matches;
    scheme.addEventListener('change', (e) => (dark = e.matches));

    void backend.watch({
      snapshot: (s) => {
        const first = !now;
        now = s;
        if (first && !s.settings.language) void backend.setLanguage(systemLanguage());
        if (first) void loadComputers();
      },
      level: (l) => (loudness = l),
    });
    void loadMics();
    // Microphones come and go while the window is out of sight.
    window.addEventListener('focus', loadMics);
  });

  function systemLanguage(): Lang {
    const code = navigator.language.slice(0, 2).toLowerCase();
    return languages.find((l) => l === code) ?? 'en';
  }

  async function loadComputers() {
    computers = await backend.computers().catch(() => []);
    picked = computers.includes(host) ? host : (computers[0] ?? '');
    if (host && !computers.includes(host)) {
      picked = '';
      typed = host;
    }
  }

  async function loadMics() {
    mics = await backend.microphones().catch(() => []);
  }

  $effect(() => {
    document.documentElement.lang = lang;
  });
  $effect(() => {
    // Silence between phrases must not leave the water raised.
    if (phase !== 'recording' && !view?.testing) loudness = 0;
  });
  $effect(() => {
    // Another screen: screen readers should notice it.
    void shown.title;
    untrack(() => {
      secret = '';
      removing = false;
    });
    void tick().then(() => {
      if (!untrack(() => asks)) title?.focus({ preventScroll: true });
    });
  });

  async function change() {
    failure = undefined;
    await loadComputers();
    choosing = true;
  }

  async function connect(e: Event) {
    e.preventDefault();
    const name = picked || typed.trim();
    failure = undefined;
    try {
      if (!name) throw new Error();
      await backend.connect(name);
      choosing = false;
    } catch {
      failure = words.choose.wrong;
    }
  }

  async function attempt(action: Promise<void>) {
    failure = undefined;
    try {
      await action;
    } catch (e) {
      failure = String(e);
    }
  }

  /** For work that fails with a `Fault`. */
  async function work(action: Promise<void>) {
    failure = undefined;
    try {
      await action;
    } catch (e) {
      const fault = e as Fault;
      failure = t(words.fault[fault.kind] ?? words.fault.local).replace('{detail}', fault.detail);
    }
  }

  function send(e: Event) {
    e.preventDefault();
    const value = secret;
    secret = '';
    if (!value) return;
    if (ask) void backend.answer(value);
    else void work(backend.install(value));
  }

  async function copy(value: string) {
    await navigator.clipboard.writeText(value).catch(() => {});
    copied = true;
    setTimeout(() => (copied = false), 2000);
  }

  const systemMic = $derived(mics.find((m) => m.default)?.name);
  const micGone = $derived(
    !!now?.settings.mic && !!mics.length && !mics.some((m) => m.name === now?.settings.mic),
  );
</script>

{#if now && view}
  <main class={dark ? 'dark' : 'light'}>
    <div class="page">
      {#if !chooses}
        <div class="computer">
          <span>{host}</span>
          <button type="button" class="plain" disabled={!!busy} onclick={change}>
            {t(words.buttons.change)}
          </button>
        </div>
      {/if}
      <header>
        <h1
          tabindex="-1"
          bind:this={title}
          class={{ bad: !chooses && (micFails || fault) }}
          aria-live="polite"
        >
          {t(shown.title)}
        </h1>
        <p>{t(shown.text)}</p>
      </header>

      {#if chooses}
        <form id="choose" onsubmit={connect}>
          {#if computers.length}
            <fieldset>
              <legend>{t(words.choose.title)}</legend>
              {#each computers as name (name)}
                <label class="option">
                  <input type="radio" name="computer" value={name} bind:group={picked} />
                  <span>{name}</span>
                </label>
              {/each}
              <label class="option">
                <input type="radio" name="computer" value="" bind:group={picked} />
                <span>{t(words.choose.other)}</span>
              </label>
            </fieldset>
          {/if}
          {#if !picked}
            <label class="field">
              {t(words.choose.address)}
              <input
                type="text"
                spellcheck="false"
                autocomplete="off"
                autocapitalize="off"
                placeholder="user@server.example.com"
                bind:value={typed}
              />
            </label>
          {/if}
        </form>
        <details>
          <summary>{t(ui.details)}</summary>
          <p>{t(words.choose.details)}</p>
        </details>
      {:else}
        <Porthole state={porthole} {lang} quiet loudness={height} />

        {#if ask?.kind === 'newServer'}
          {@render code(words.fingerprint, ask.detail)}
        {:else if asks}
          <form id="answer" onsubmit={send}>
            <label class="field">
              {ask?.kind === 'other' ? ask.detail : t(words.password)}
              <!-- svelte-ignore a11y_autofocus -->
              <input type="password" autocomplete="off" autofocus bind:value={secret} />
              {#if ask?.again}<small class="bad">{t(words.fault.wrongPassword)}</small>{/if}
            </label>
          </form>
        {:else if view.command && phase === 'ready' && !view.testing && !micFails}
          {@render code(words.command, view.command)}
        {/if}

        {#if !problem && !ask && !busy}<div class="field">
            <label for="mic">{t(words.mic.label)}</label>
            <div class="row">
              <select
                id="mic"
                value={now.settings.mic ?? ''}
                onchange={(e) => backend.chooseMicrophone(e.currentTarget.value || null)}
              >
                <option value="">
                  {systemMic
                    ? t(words.mic.system).replace('{name}', systemMic)
                    : t(words.mic.systemPlain)}
                </option>
                {#if micGone}
                  <option value={now.settings.mic}>
                    {t(words.mic.gone).replace('{name}', now.settings.mic!)}
                  </option>
                {/if}
                {#each mics as mic (mic.name)}<option value={mic.name}>{mic.name}</option>{/each}
              </select>
              <button
                type="button"
                class="plain"
                disabled={phase === 'recording'}
                onclick={() => backend.testMicrophone(!view.testing)}
              >
                {t(view.testing ? words.buttons.stop : words.buttons.test)}
              </button>
            </div>
          </div>{/if}

        <details>
          <summary>{t(technical || problem || ask ? ui.details : words.more)}</summary>
          {#if technical}<pre>{technical}</pre>{/if}
          {#if problem?.kind === 'missingPackages'}
            {@render code(words.willRun, problem.detail)}
          {/if}
          {#if ask || problem?.kind === 'denied'}<p>{t(words.ownKey)}</p>{/if}
          <label class="check">
            <input
              type="checkbox"
              checked={now.settings.alwaysOn}
              onchange={(e) => attempt(backend.setAlwaysOn(e.currentTarget.checked))}
            />
            <span>{t(words.mic.always)}<small>{t(words.mic.alwaysNote)}</small></span>
          </label>
          <label class="language">
            {t(words.language)}
            <select
              value={lang}
              onchange={(e) => backend.setLanguage(e.currentTarget.value as Lang)}
            >
              <option value="ru">Русский</option>
              <option value="en">English</option>
              <option value="kk">Қазақша</option>
            </select>
          </label>
          <button
            type="button"
            class="plain"
            onclick={() => {
              if (removing) void attempt(backend.removeFromComputer());
              removing = !removing;
            }}
          >
            {t(removing ? words.buttons.really : words.buttons.remove)}
          </button>
          <p>Micferry {now.version}</p>
        </details>
      {/if}
      {#if failure}
        <p class="note bad" role="alert">{typeof failure === 'string' ? failure : t(failure)}</p>
      {/if}
    </div>

    <footer>
      {#if chooses}
        {#if host}
          <button type="button" class="plain" onclick={() => (choosing = false)}>
            {t(words.buttons.cancel)}
          </button>
        {/if}
        <span class="gap"></span>
        <button type="submit" form="choose" class="main">{t(words.buttons.connect)}</button>
      {:else}
        <span class="gap"></span>
        {#if ask}
          <button type="button" class="plain" onclick={() => backend.answer(null)}>
            {t(words.buttons.cancel)}
          </button>
          {#if ask.kind === 'newServer'}
            <button type="button" class="main" onclick={() => backend.answer('yes')}>
              {t(words.buttons.trust)}
            </button>
          {:else}
            <button type="submit" form="answer" class="main">{t(words.buttons.next)}</button>
          {/if}
        {:else if busy}
          <!-- Nothing to press until it ends. -->
        {:else if problem?.kind === 'missingPackages'}
          <button type="submit" form="answer" class="main">{t(words.buttons.install)}</button>
        {:else if micFails}
          <button type="button" class="main" onclick={() => backend.openMicrophoneSettings()}>
            {t(words.buttons.settings)}
          </button>
        {:else if problem && needsLogin.includes(problem.kind)}
          <button type="button" class="plain" onclick={() => attempt(backend.turnOn())}>
            {t(words.buttons.retry)}
          </button>
          <button type="button" class="main" onclick={() => work(backend.logIn())}>
            {t(problem.kind === 'denied' ? words.buttons.login : words.buttons.next)}
          </button>
        {:else if problem}
          <button type="button" class="main" onclick={() => attempt(backend.turnOn())}>
            {t(problem.kind === 'replaced' ? words.buttons.here : words.buttons.retry)}
          </button>
        {:else if phase === 'off'}
          <button type="button" class="main" onclick={() => attempt(backend.turnOn())}>
            {t(words.buttons.on)}
          </button>
        {:else}
          <button type="button" class="quiet" onclick={() => attempt(backend.turnOff())}>
            {t(words.buttons.off)}
          </button>
        {/if}
      {/if}
    </footer>
    {#if !chooses}<p class="stays">{t(words.stays[now.system])}</p>{/if}
  </main>
{/if}

{#snippet code(label: Text, value: string)}
  <div class="field">
    <span id="command">{t(label)}</span>
    <div class="code">
      <code aria-labelledby="command">{value}</code>
      <button type="button" class="plain" onclick={() => copy(value)}>
        {t(copied ? ui.copied : ui.copy)}
      </button>
    </div>
  </div>
{/snippet}

<style>
  main {
    height: 100vh;
    display: flex;
    flex-direction: column;
    background: var(--ground);
    color: var(--ink);
    cursor: default;
  }
  .page {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 24px 28px 16px;
    display: flex;
    flex-direction: column;
    gap: 20px;
  }
  .computer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin: -12px 0 -12px;
    color: var(--soft);
  }
  .computer span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .computer button {
    flex: none;
    min-height: 36px;
    margin-right: -12px;
    font-size: 14px;
  }
  h1 {
    margin: 0 0 8px;
    font-size: 26px;
    line-height: 1.2;
    font-weight: 650;
    letter-spacing: -0.015em;
    text-wrap: balance;
    overflow-wrap: anywhere;
    outline: none;
  }
  header p {
    margin: 0;
    font-size: 16px;
    color: var(--soft);
    overflow-wrap: anywhere;
  }
  .bad {
    color: var(--alarm);
  }
  small {
    display: block;
    font-size: 13px;
    color: var(--soft);
  }

  form {
    display: grid;
    gap: 20px;
  }
  fieldset {
    border: 0;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 8px;
    min-width: 0;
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
    overflow-wrap: anywhere;
    transition: box-shadow 150ms;
  }
  .option:has(:checked) {
    box-shadow: inset 0 0 0 2px var(--accent);
  }
  .option:has(:focus-visible) {
    outline: 3px solid color-mix(in srgb, var(--accent) 60%, transparent);
    outline-offset: 2px;
  }
  input[type='radio'],
  input[type='checkbox'] {
    width: 18px;
    height: 18px;
    margin: 0;
    accent-color: var(--accent);
  }

  .field {
    display: grid;
    gap: 6px;
    font-size: 14px;
    font-weight: 600;
  }
  .field input,
  select {
    width: 100%;
    min-width: 0;
    min-height: 40px;
    padding: 8px 12px;
    border: 1px solid var(--soft);
    border-radius: 8px;
    background: var(--ground);
    font-size: 15px;
    font-weight: 400;
    text-overflow: ellipsis;
  }
  .row,
  .code {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 8px;
    align-items: center;
  }
  .code {
    padding: 4px 4px 4px 16px;
    border-radius: 8px;
    background: var(--sunken);
  }
  code,
  pre {
    font:
      14px/1.5 ui-monospace,
      Menlo,
      Consolas,
      monospace;
    overflow-wrap: anywhere;
    white-space: pre-wrap;
    user-select: text;
  }
  code {
    user-select: all;
  }
  .note {
    margin: 0;
    padding: 12px 16px;
    border-radius: 8px;
    background: var(--sunken);
    overflow-wrap: anywhere;
    user-select: text;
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
  details p,
  pre {
    margin: 8px 0;
  }
  .check,
  .language {
    display: grid;
    grid-template-columns: 20px minmax(0, 1fr);
    gap: 12px;
    align-items: start;
    padding: 8px 0;
    color: var(--ink);
  }
  .language {
    grid-template-columns: auto 160px;
    justify-content: space-between;
    align-items: center;
  }

  footer {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 12px 28px;
  }
  .gap {
    flex: 1;
  }
  .stays {
    margin: 0;
    padding: 0 28px 16px;
    font-size: 13px;
    color: var(--soft);
  }
  button {
    border: 0;
    border-radius: 8px;
    min-height: 44px;
    padding: 8px 20px;
    font-weight: 600;
    transition: background 150ms;
  }
  button:disabled {
    opacity: 0.5;
  }
  .main {
    background: var(--accent);
    color: var(--on-accent);
  }
  .main:hover {
    background: var(--accent-hover);
  }
  .quiet {
    background: transparent;
    box-shadow: inset 0 0 0 1px var(--accent);
    color: var(--accent);
  }
  .plain {
    background: transparent;
    color: var(--accent);
    padding-inline: 12px;
  }
  .row .plain,
  .code .plain {
    min-height: 40px;
    font-size: 14px;
  }
  .plain:hover:enabled,
  .quiet:hover {
    background: color-mix(in srgb, var(--accent) 12%, transparent);
  }
  footer .plain:first-child {
    margin-left: -12px;
  }
</style>
