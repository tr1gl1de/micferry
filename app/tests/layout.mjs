// Opens the built pages in a real browser and looks for text that does not fit
// into the window, in every state, in every language.
import { mkdirSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { chromium } from 'playwright-core';
import { preview } from 'vite';

const executablePath = process.env.BROWSER_PATH;
const browser = await chromium.launch(executablePath ? { executablePath } : { channel: 'chrome' });
const shots = process.env.SCREENSHOTS;
if (shots) mkdirSync(shots, { recursive: true });
let problems = 0;

const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
page.on('pageerror', (e) => {
  problems++;
  console.error(`script error: ${e.message}`);
});
await page.goto(pathToFileURL('dist-mockup/mockup.html').href);
await page.click('#all');
for (const lang of ['ru', 'en', 'kk']) {
  await page.selectOption('#language', lang);
  const found = await page.evaluate(() => {
    const bad = [];
    for (const figure of document.querySelectorAll('.gallery > figure')) {
      const name = figure.querySelector('figcaption').textContent;
      const page = figure.querySelector('.page');
      const over = page.scrollHeight - page.clientHeight;
      if (over > 0) bad.push(`${name}: ${over}px too tall`);
      for (const e of figure.querySelectorAll('.window *'))
        if (e.scrollWidth > e.clientWidth + 1 && getComputedStyle(e).display !== 'inline')
          if (!e.closest('svg, legend')) bad.push(`${name}: <${e.localName}> is too wide`);
      for (const b of figure.querySelectorAll('footer button'))
        if (b.offsetHeight > 48) bad.push(`${name}: button in two lines: ${b.textContent}`);
    }
    return bad;
  });
  for (const f of found) console.error(`${lang}: ${f}`);
  problems += found.length;
  if (shots) await page.screenshot({ path: `${shots}/all-${lang}.png`, fullPage: true });
}
if (shots) {
  await page.check('#dark');
  await page.screenshot({ path: `${shots}/all-dark.png`, fullPage: true });
}
if (shots) {
  await page.uncheck('#dark');
  await page.selectOption('#language', 'ru');
  await page.click('#all');
  await page.setViewportSize({ width: 900, height: 700 });
  for (const [path, id] of [
    ['mac', 'connect'],
    ['here', 'prepare'],
    ['mac', 'test'],
    ['mac', 'connect-offline'],
    ['other', 'pair-done'],
    ['mac', 'test-listening'],
  ]) {
    await page.selectOption('#path', path);
    await page.selectOption('#screen', id);
    await page.waitForTimeout(700);
    await page.locator('.window').screenshot({ path: `${shots}/${id}.png` });
  }
}
const phone = await browser.newPage({ viewport: { width: 375, height: 800 } });
await phone.goto(pathToFileURL('dist-mockup/mockup.html').href);
const width = await phone.evaluate(() => document.documentElement.scrollWidth);
if (width > 375) {
  problems++;
  console.error(`on a phone the page is ${width}px wide`);
}
await theApp();
console.log(problems ? `${problems} problems` : 'Everything fits in three languages');
await browser.close();
process.exit(problems ? 1 : 0);

/** The real window with made-up data. */
async function theApp() {
  const server = await preview({ preview: { port: 0 }, logLevel: 'error' });
  const app = await browser.newPage({ viewport: { width: 480, height: 740 } });
  app.on('pageerror', (e) => {
    problems++;
    console.error(`script error in the app: ${e.message}`);
  });
  await app.goto(server.resolvedUrls.local[0]);
  const host = 'home-pc';
  const kinds = ['badAddress', 'unreachable', 'denied', 'hostKeyChanged', 'hostKeyUnknown'];
  kinds.push('notLinux', 'noSsh', 'lost', 'replaced', 'missingPackages', 'agent');
  const install = 'sudo apt-get update && sudo apt-get install --no-remove pulseaudio';
  const states = [
    ['choose', {}, null],
    ...['off', 'connecting', 'installing', 'recording', 'retrying'].map((p) => [p, { phase: p }]),
    ['ready', { phase: 'ready', command: 'claude-voice' }],
    ['testing', { phase: 'ready', testing: true }],
    ['silent', { phase: 'recording', micSilent: true }],
    ...kinds.map((kind) => [
      kind,
      {
        phase: 'problem',
        problem: { kind, detail: kind === 'missingPackages' ? install : '', packages: [] },
      },
    ]),
  ];
  for (const kind of ['newServer', 'passphrase', 'password', 'other']) {
    const detail = kind === 'newServer' ? `SHA256:${'Example'.repeat(6)}1` : 'Verification code:';
    const ask = { kind, detail, again: true };
    states.push([`ask-${kind}`, { phase: 'problem' }, host, { ask }]);
  }
  for (const busy of ['login', 'install']) states.push([busy, {}, host, { busy }]);
  for (const language of ['ru', 'en', 'kk'])
    for (const [name, view, to = host, more] of states) {
      await app.evaluate((detail) => window.dispatchEvent(new CustomEvent('demo', { detail })), {
        view,
        settings: { host: to, language, mic: 'USB Microphone' },
        level: 0.08,
        ...more,
      });
      await app.waitForTimeout(30);
      const found = await app.evaluate(() => {
        const bad = [];
        const page = document.querySelector('.page');
        const over = page.scrollHeight - page.clientHeight;
        if (over > 0) bad.push(`${over}px too tall`);
        for (const e of document.querySelectorAll('main *'))
          if (e.scrollWidth > e.clientWidth + 1 && getComputedStyle(e).display !== 'inline')
            if (!e.closest('svg, legend, select, .computer'))
              bad.push(`<${e.localName}> is too wide`);
        for (const b of document.querySelectorAll('footer button'))
          if (b.offsetHeight > 48) bad.push(`button in two lines: ${b.textContent.trim()}`);
        return bad;
      });
      for (const f of found) console.error(`app, ${language}, ${name}: ${f}`);
      problems += found.length;
      if (shots) {
        await app.waitForTimeout(250);
        await app.screenshot({ path: `${shots}/app-${language}-${name}.png` });
      }
    }
  await server.close();
}
