import { mkdir, mkdtemp, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { checkRuntime } from './runtime.mjs';
import { recordSource } from './source.mjs';
import { checkAssets } from './assets.mjs';
import { checkLayout } from './layout.mjs';
import { checkExamples } from './examples.mjs';
import { checkFailures } from './failures.mjs';
import { checkNoJs } from './no-js.mjs';
import { checkTour } from './tour.mjs';

// Playwright is a test-environment dependency, never a site runtime dependency.
await mkdir('artifacts/landing-page', { recursive: true });
const output = process.env.LANDING_ARTIFACT_DIR ? resolve(process.env.LANDING_ARTIFACT_DIR)
  : await mkdtemp(resolve('artifacts/landing-page/run-'));
const base = process.env.LANDING_URL || 'http://localhost:8793/';
await mkdir(output, { recursive: true });
const report = { level: 'static/local', base, output, started: new Date().toISOString(), checks: [] };
let browser;
let stage = 'source provenance';
async function run(name, level, check) {
  try {
    await check();
    report.checks.push({ name, level, result: 'pass' });
  } catch (error) {
    report.checks.push({ name, level, result: 'fail', error: String(error.stack || error) });
    process.exitCode = 1;
  }
}
try {
  report.source = await recordSource(output);
  await run('installed runtime examples on both backends', 'static/local', () => checkRuntime(output));
  stage = 'browser startup';
  const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
  browser = await chromium.launch({
    headless: true,
    ...(process.env.CHROMIUM_EXECUTABLE ? { executablePath: process.env.CHROMIUM_EXECUTABLE } : {}),
  });
  report.browser = browser.version();
  await run('HTTP assets match source', 'static/local', () => checkAssets(browser, base, output));
  for (const [name, width, height] of [['desktop', 1440, 1000], ['mobile', 390, 844], ['narrow', 320, 740]]) {
    await run(`${name} layout and navigation`, 'static/local', () => checkLayout(browser, base, output, name, width, height));
  }
  await run('example sources and clipboard', 'static/local', () => checkExamples(browser, base));
  await run('language tour sources, outputs, downloads, and clipboard with/without JS', 'static/local', () => checkTour(browser, base));
  await run('fetch failure and race recovery', 'mocked local', () => checkFailures(browser, base));
  await run('no-JavaScript navigation', 'static/local', () => checkNoJs(browser, base, output));
} catch (error) {
  report.checks.push({ name: stage, level: 'static/local', result: 'fail', error: String(error.stack || error) });
  process.exitCode = 1;
} finally {
  await browser?.close();
  report.finished = new Date().toISOString();
  await writeFile(`${output}/browser-report.json`, JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report, null, 2));
}