import type { Backend, Mic, Snapshot } from './backend';

type News = Parameters<Backend['watch']>[0];

const start: Snapshot = {
  view: {
    phase: 'off',
    command: '',
    problem: null,
    micProblem: null,
    micSilent: false,
    testing: false,
  },
  settings: { host: null, enabled: false, mic: null, alwaysOn: false, language: null },
  system: 'mac',
  version: '0.0.0',
  ask: null,
  busy: null,
};
const mics: Mic[] = [
  { name: 'MacBook Air Microphone', default: true },
  { name: 'USB Microphone', default: false },
];

let news: News | undefined;
let now = start;
let list = ['home-pc', 'work-server'];

function change(view: Partial<Snapshot['view']>, settings: Partial<Snapshot['settings']> = {}) {
  now = { ...now, view: { ...now.view, ...view }, settings: { ...now.settings, ...settings } };
  news?.snapshot(now);
}

function on(host = now.settings.host) {
  change({ ...start.view, phase: 'connecting' }, { host, enabled: true });
  setTimeout(() => {
    if (now.view.phase === 'connecting') change({ phase: 'ready', command: 'claude-voice' });
  }, 1200);
}

/** Made-up data for a browser, for tests of the layout and for screenshots. */
export const demo: Backend = {
  async watch(to) {
    news = to;
    // Tests put any state on the screen with this event.
    window.addEventListener('demo', (e) => {
      const {
        view,
        settings,
        computers,
        level,
        ask = null,
        busy = null,
      } = (e as CustomEvent).detail;
      if (computers) list = computers;
      if (view || settings) {
        now = {
          ...start,
          view: { ...start.view, ...view },
          settings: { ...start.settings, ...settings },
          ask,
          busy,
        };
        to.snapshot(now);
      }
      if (level !== undefined) to.level(level);
    });
    to.snapshot(now);
  },
  computers: async () => list,
  microphones: async () => mics,
  connect: async (host) => on(host),
  turnOn: async () => on(),
  turnOff: async () => change(start.view, { enabled: false }),
  chooseMicrophone: async (mic) => change({}, { mic }),
  setAlwaysOn: async (alwaysOn) => change({}, { alwaysOn }),
  setLanguage: async (language) => change({}, { language }),
  testMicrophone: async (testing) => change({ testing }),
  logIn: async () => on(),
  answer: async () => {},
  install: async () => on(),
  openMicrophoneSettings: async () => {},
  removeFromComputer: async () => change(start.view, { host: null, enabled: false }),
};
