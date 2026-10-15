import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { examples } from '../js/example-data.js';

/** Compare every interactive example and clipboard result with canonical files. */
export async function checkExamples(browser, base) {
  const context = await browser.newContext({ permissions: ['clipboard-read', 'clipboard-write'] });
  const page = await context.newPage();
  try {
    await page.goto(base, { waitUntil: 'networkidle' });
    for (const name of ['ownership', 'async', 'filesystem']) {
      const source = (await readFile(`site/examples/${name}.tether`, 'utf8')).trimEnd();
      const button = page.locator(`[data-example="${name}"]`);
      await button.click();
      await page.waitForFunction((filename) => document.querySelector('#example-filename').textContent === filename, `${name}.tether`);
      assert.equal(await page.locator('#example-status').getAttribute('role'), 'status');
      assert.equal(await page.locator('#example-status').textContent(), `Showing ${name}.tether.`);
      assert.equal(await page.locator('#example-code').textContent(), source);
      assert.equal(await page.locator('#example-output').textContent(), examples[name].output);
      assert.equal(await page.locator('#example-description').textContent(), examples[name].description);
      assert.equal(await button.getAttribute('aria-pressed'), 'true');
      assert.equal(await page.locator('[data-example][aria-pressed="true"]').count(), 1);
      assert.equal(await page.locator('#example-download').getAttribute('href'), `examples/${name}.tether`);
      await page.locator('[data-copy="example-code"]').click();
      await page.getByRole('status').filter({ hasText: 'Code copied to clipboard.' }).waitFor();
      assert.equal(await page.evaluate(() => navigator.clipboard.readText()), source);
    }
    for (const id of ['install-command', 'hello-code', 'run-command', 'server-code']) {
      await page.locator(`[data-copy="${id}"]`).click();
      assert.equal(await page.evaluate(() => navigator.clipboard.readText()), await page.locator(`#${id}`).textContent());
    }
    assert.equal((await readFile('site/examples/hello.tether', 'utf8')).trim(), (await page.locator('#hello-code').textContent()).trim());
    assert.equal((await readFile('site/serve.tether', 'utf8')).includes(await page.locator('#server-code').textContent()), true);
  } finally {
    await context.close();
  }
}