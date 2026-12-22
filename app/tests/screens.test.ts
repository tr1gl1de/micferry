import { expect, test } from 'vitest';
import { ui } from '../src/lib/i18n';
import { flows, follow, screens, screensOf, type FlowId, type ScreenId } from '../src/lib/screens';

const ids = Object.keys(screens) as ScreenId[];
const paths = Object.keys(flows) as FlowId[];

/** Every [ru, en, kk] triple inside a value. */
function texts(value: unknown): string[][] {
  if (Array.isArray(value) && value.length === 3 && value.every((v) => typeof v === 'string'))
    return [value];
  if (value && typeof value === 'object') return Object.values(value).flatMap(texts);
  return [];
}

function links(id: ScreenId) {
  const s = screens[id] as (typeof screens)[ScreenId] & Record<string, any>;
  const options = (s.blocks ?? []).flatMap((b: any) => b.options ?? []);
  return [s.primary, s.secondary, { to: s.auto }, ...options].filter((l: any) => l?.to) as {
    to: string;
    flow?: string;
  }[];
}

test('every text exists in all three languages', () => {
  const all = texts({ screens, flows, ui });
  expect(all.length).toBeGreaterThan(200);
  for (const text of all) for (const one of text) expect(one.trim(), String(text)).not.toBe('');
});

test('Kazakh is not a copy of the Russian text', () => {
  for (const [ru, en, kk] of texts({ screens, ui }))
    if (ru !== en && ru.length > 16) expect(kk, ru).not.toBe(ru);
});

test('names, commands and placeholders are the same in all languages', () => {
  const marks = /home-pc|work-server|\{\w\}|Micferry|API|SHA256|ssh [\w-]+|\/voice/g;
  for (const text of texts({ screens, ui })) {
    const found = text.map((one) => [...new Set(one.match(marks) ?? [])].sort().join());
    expect(new Set(found.map((f) => f.replace(/\/voice,?/, ''))).size, String(text)).toBe(1);
  }
});

test('technical words appear only under "Details"', () => {
  const words = /PulseAudio|SSH|\bport\b|порт\b|агент|\bagent\b/i;
  for (const id of ids) {
    const { details: _, blocks, ...rest } = screens[id] as Record<string, any>;
    const visible = (blocks ?? []).filter((b: any) => b.kind !== 'code');
    for (const text of texts({ rest, visible }))
      for (const one of text) expect(one, id).not.toMatch(words);
  }
});

test('every button leads to an existing screen', () => {
  for (const path of paths)
    for (const id of screensOf(path))
      for (const { to, flow } of links(id)) {
        const next = follow(path, id, to, flow);
        expect(screensOf(next.flow), `${path}/${id} → ${to}`).toContain(next.id);
      }
});

test('no screen is a dead end, and preparing takes at most four steps', () => {
  for (const id of ids) expect(links(id).length, id).toBeGreaterThan(0);
  for (const path of paths) expect(flows[path].stages.length).toBeLessThanOrEqual(4);
});

test('each path can be finished with the main button alone', () => {
  for (const [path, end] of [
    ['mac', 'done'],
    ['here', 'done'],
    ['other', 'pair-done'],
    ['away', 'done'],
  ] as const) {
    let place = { flow: path as FlowId, id: flows[path].stages[0] as ScreenId };
    for (let i = 0; i < 20 && place.id !== end; i++) {
      const s = screens[place.id] as Record<string, any>;
      const options = (s.blocks ?? []).flatMap((b: any) => (b.kind === 'choice' ? b.options : []));
      const option = options.find((o: any) => o.flow === path) ?? options[0];
      const link = s.auto ? { to: s.auto } : s.primary.to ? s.primary : option;
      place = follow(place.flow, place.id, link.to, link.flow);
    }
    expect(place.id, path).toBe(end);
  }
});
