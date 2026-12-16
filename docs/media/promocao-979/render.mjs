// Renders the promo-979 explainer pages to PNG with headless Chromium.
// Run from this directory: node render.mjs <path-to-playwright-core-node_modules>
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
for (const name of ['01-visao-geral', '02-arquitetura', '03-fluxo-oidc']) {
  await page.goto('file://' + path.join(here, `${name}.html`));
  await page.waitForTimeout(150);
  await page.screenshot({ path: path.join(here, `${name}.png`), fullPage: true });
  console.log(`rendered ${name}.png`);
}
await browser.close();
