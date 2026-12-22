<script lang="ts">
  import Wizard from './lib/Wizard.svelte';
  import { languages, say, type Lang, type Text } from './lib/i18n';
  import {
    flows,
    follow,
    screen,
    screens,
    screensOf,
    type FlowId,
    type Screen,
    type ScreenId,
  } from './lib/screens';

  let flow = $state<FlowId>('mac');
  let id = $state<ScreenId>('connect');
  let lang = $state<Lang>('ru');
  let theme = $state<'light' | 'dark'>('light');
  let all = $state(false);
  let history = $state<{ flow: FlowId; id: ScreenId }[]>([]);

  const words = {
    title: ['Макет мастера настройки', 'Setup wizard mock-up', 'Баптау шеберінің макеті'],
    hint: [
      'Нажимайте кнопки в окне или выберите экран здесь. Все данные вымышлены.',
      'Press the buttons in the window or choose a screen here. All data is made up.',
      'Терезедегі түймелерді басыңыз немесе экранды осыдан таңдаңыз. Барлық дерек ойдан алынған.',
    ],
    path: ['Путь', 'Path', 'Жол'],
    screen: ['Экран', 'Screen', 'Экран'],
    language: ['Язык', 'Language', 'Тіл'],
    dark: ['Тёмная тема', 'Dark theme', 'Күңгірт тақырып'],
    all: ['Показать все экраны', 'Show all screens', 'Барлық экранды көрсету'],
    one: ['Вернуться к одному окну', 'Back to one window', 'Бір терезеге оралу'],
  } satisfies Record<string, Text>;
  const moods: Record<Screen['mood'], Text> = {
    normal: ['обычный', 'normal', 'қалыпты'],
    loading: ['загрузка', 'loading', 'жүктелу'],
    error: ['ошибка', 'error', 'қате'],
    success: ['успех', 'success', 'сәтті'],
  };
  const t = (text: Text) => say(text, lang);
  const label = (s: ScreenId) => {
    const { name, mood } = screen(s);
    return mood === 'normal' ? t(name) : `${t(name)} (${t(moods[mood])})`;
  };

  function show(place: { flow: FlowId; id: ScreenId }) {
    history.push({ flow, id });
    ({ flow, id } = place);
  }
  function back() {
    const place = history.pop();
    if (place) ({ flow, id } = place);
  }
  function choosePath() {
    history = [];
    id = flows[flow].stages[0] as ScreenId;
  }
  const systemOf = (s: ScreenId): FlowId =>
    (Object.keys(flows) as FlowId[]).find((f) => screensOf(f).includes(s))!;

  $effect(() => {
    document.documentElement.lang = lang;
  });
</script>

<main class={theme}>
  <aside>
    <svg viewBox="0 0 64 64" aria-hidden="true">
      <rect x="24" y="6" width="16" height="31" rx="8" fill="var(--voice)" />
      <path
        d="M7 29H19.5V32.5A12.5 12.5 0 0 0 44.5 32.5V29H57C56 42 46 50 32 50S8 42 7 29Z"
        fill="var(--hull)"
      />
      <path
        d="M8 57.5C12 57.5 12 54.5 16 54.5S20 57.5 24 57.5S28 54.5 32 54.5S36 57.5 40 57.5S44 54.5 48 54.5S52 57.5 56 57.5"
        fill="none"
        stroke="var(--hull)"
        stroke-width="3.5"
        stroke-linecap="round"
      />
    </svg>
    <h2>{t(words.title)}</h2>
    <p>{t(words.hint)}</p>

    {#if !all}
      <label>
        {t(words.path)}
        <select id="path" bind:value={flow} onchange={choosePath}>
          {#each Object.entries(flows) as [key, f] (key)}
            <option value={key}>{t(f.name)}</option>
          {/each}
        </select>
      </label>
      <label>
        {t(words.screen)}
        <select
          id="screen"
          value={id}
          onchange={(e) => show({ flow, id: e.currentTarget.value as ScreenId })}
        >
          {#each screensOf(flow) as s (s)}<option value={s}>{label(s)}</option>{/each}
        </select>
      </label>
    {/if}
    <label>
      {t(words.language)}
      <select id="language" bind:value={lang}>
        {#each languages as l (l)}
          <option value={l}>{{ ru: 'Русский', en: 'English', kk: 'Қазақша' }[l]}</option>
        {/each}
      </select>
    </label>
    <label class="check">
      <input
        id="dark"
        type="checkbox"
        checked={theme === 'dark'}
        onchange={(e) => (theme = e.currentTarget.checked ? 'dark' : 'light')}
      />
      {t(words.dark)}
    </label>
    <button type="button" id="all" onclick={() => (all = !all)}>
      {t(all ? words.one : words.all)}
    </button>
  </aside>

  {#if all}
    <div class="gallery">
      {#each Object.keys(screens) as ScreenId[] as s (s)}
        <figure>
          <figcaption>{label(s)}</figcaption>
          <div class="scaled"><Wizard id={s} flow={systemOf(s)} {lang} {theme} live={false} /></div>
        </figure>
      {/each}
    </div>
  {:else}
    <div class="stage">
      <Wizard
        {id}
        {flow}
        {lang}
        {theme}
        go={(to, other) => show(follow(flow, id, to, other))}
        back={history.length ? back : undefined}
      />
    </div>
  {/if}
</main>

<style>
  main {
    min-height: 100vh;
    display: grid;
    grid-template-columns: 280px minmax(0, 1fr);
    background: var(--desk);
    color: var(--ink);
  }
  .light {
    --desk: #dfe8f8;
  }
  .dark {
    --desk: #0a1224;
  }
  aside {
    padding: 32px 24px;
    background: var(--ground);
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  aside svg {
    width: 56px;
  }
  h2 {
    margin: 0;
    font-size: 21px;
    line-height: 1.25;
  }
  p {
    margin: 0;
    color: var(--soft);
  }
  label {
    display: grid;
    gap: 6px;
    font-weight: 600;
    font-size: 14px;
  }
  select {
    width: 100%;
    min-height: 44px;
    padding: 8px 12px;
    font-size: 15px;
    font-weight: 400;
    border: 1px solid var(--soft);
    border-radius: 8px;
    background: var(--ground);
  }
  .check {
    grid-template-columns: 20px 1fr;
    align-items: center;
    min-height: 44px;
  }
  .check input {
    width: 18px;
    height: 18px;
    margin: 0;
    accent-color: var(--accent);
  }
  button {
    min-height: 44px;
    border: 1px solid var(--accent);
    border-radius: 8px;
    background: transparent;
    color: var(--accent);
    font-weight: 600;
    cursor: pointer;
  }
  .stage {
    display: grid;
    grid-template-columns: minmax(0, 560px);
    justify-content: center;
    align-content: center;
    padding: 32px 16px;
  }
  .gallery {
    padding: 32px;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(336px, 1fr));
    gap: 32px 24px;
  }
  figure {
    margin: 0;
  }
  figcaption {
    margin-bottom: 8px;
    font-weight: 600;
    font-size: 14px;
  }
  .scaled {
    width: 336px;
    height: 384px;
  }
  .scaled :global(.window) {
    max-width: none;
    transform: scale(0.6);
    transform-origin: 0 0;
  }
  @media (max-width: 900px) {
    main {
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: auto 1fr;
    }
  }
</style>
