import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { Lang } from './i18n';
import { demo } from './demo';

export type Phase =
  'off' | 'connecting' | 'installing' | 'ready' | 'recording' | 'retrying' | 'problem';

export type ProblemKind =
  | 'badAddress'
  | 'unreachable'
  | 'denied'
  | 'hostKeyChanged'
  | 'hostKeyUnknown'
  | 'notLinux'
  | 'noSsh'
  | 'lost'
  | 'replaced'
  | 'missingPackages'
  | 'agent';

/** The same as `Snapshot` in src-tauri/src/desktop.rs. */
export interface Snapshot {
  view: {
    phase: Phase;
    command: string;
    problem: { kind: ProblemKind; detail: string; packages: string[] } | null;
    micProblem: string | null;
    micSilent: boolean;
    testing: boolean;
  };
  settings: {
    host: string | null;
    enabled: boolean;
    mic: string | null;
    alwaysOn: boolean;
    language: Lang | null;
  };
  system: 'mac' | 'windows';
  version: string;
  ask: { kind: AskKind; detail: string; again: boolean } | null;
  busy: 'login' | 'install' | null;
}

export type AskKind = 'newServer' | 'passphrase' | 'password' | 'other';

/** The same as `Fault` in src-tauri/src/desktop.rs. */
export interface Fault {
  kind: 'denied' | 'notLinux' | 'connect' | 'wrongPassword' | 'notAdmin' | 'failed' | 'local';
  detail: string;
}

export interface Mic {
  name: string;
  default: boolean;
}

export interface Backend {
  watch(news: { snapshot: (s: Snapshot) => void; level: (l: number) => void }): Promise<void>;
  computers(): Promise<string[]>;
  microphones(): Promise<Mic[]>;
  connect(host: string): Promise<void>;
  turnOn(): Promise<void>;
  turnOff(): Promise<void>;
  chooseMicrophone(name: string | null): Promise<void>;
  setAlwaysOn(on: boolean): Promise<void>;
  setLanguage(language: Lang): Promise<void>;
  testMicrophone(on: boolean): Promise<void>;
  /** Rejects with a `Fault`, and so does `install`. */
  logIn(): Promise<void>;
  answer(text: string | null): Promise<void>;
  install(password: string): Promise<void>;
  openMicrophoneSettings(): Promise<void>;
  removeFromComputer(): Promise<void>;
}

const real: Backend = {
  async watch(news) {
    await listen<Snapshot>('snapshot', (e) => news.snapshot(e.payload));
    await listen<number>('level', (e) => news.level(e.payload));
    news.snapshot(await invoke<Snapshot>('snapshot'));
  },
  computers: () => invoke('computers'),
  microphones: () => invoke('microphones'),
  connect: (host) => invoke('connect', { host }),
  turnOn: () => invoke('turn_on'),
  turnOff: () => invoke('turn_off'),
  chooseMicrophone: (name) => invoke('choose_microphone', { name }),
  setAlwaysOn: (on) => invoke('set_always_on', { on }),
  setLanguage: (language) => invoke('set_language', { language }),
  testMicrophone: (on) => invoke('test_microphone', { on }),
  logIn: () => invoke('log_in'),
  answer: (text) => invoke('answer', { text }),
  install: (password) => invoke('install', { password }),
  openMicrophoneSettings: () => invoke('open_microphone_settings'),
  removeFromComputer: () => invoke('remove_from_computer'),
};

/** In an ordinary browser the window works with made-up data. */
export const backend: Backend = isTauri() ? real : demo;
