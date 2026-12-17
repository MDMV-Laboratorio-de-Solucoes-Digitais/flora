// Renders the consolidation explainer page to PNG with headless Chromium.
// Run from this directory: node render.mjs <node_modules dir containing playwright-core>
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const require = createRequire(import.meta.url);
const modulesRoot = process.argv[2];
if (!modulesRoot) {
  console.error('usage: node render.mjs <node_modules dir containing playwright-core>');
  process.exit(1);
}
const { chromium } = require(path.join(modulesRoot, 'playwright-core'));

const here = path.dirname(fileURLToPath(import.meta.url));
const browser = await chromium.launch({ headless: true });
const page = await browser.newPage({ viewport: { width: 1400, height: 900 } });
await page.goto('file://' + path.join(here, '01-consolidacao.html'));
await page.waitForTimeout(150);
await page.screenshot({ path: path.join(here, '01-consolidacao.png'), fullPage: true });
console.log('rendered 01-consolidacao.png');
await browser.close();
