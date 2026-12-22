// Opens the built mock-up in a real browser and looks for text that does not
// fit into the window, on every screen, in every language.
import { mkdirSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { chromium } from 'playwright-core';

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
await page.goto(pathToFileURL('dist/index.html').href);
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
await phone.goto(pathToFileURL('dist/index.html').href);
const width = await phone.evaluate(() => document.documentElement.scrollWidth);
if (width > 375) {
  problems++;
  console.error(`on a phone the page is ${width}px wide`);
}
console.log(problems ? `${problems} problems` : 'Everything fits in three languages');
await browser.close();
process.exit(problems ? 1 : 0);
