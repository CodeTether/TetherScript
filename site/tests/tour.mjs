import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { tourExamples } from '../js/tour-data.js';

/** Keep the always-readable language tour synchronized with runnable downloads. */
export async function checkTour(browser, base) {
  for (const javaScriptEnabled of [true, false]) {
    const context = await browser.newContext({ javaScriptEnabled,
      permissions: javaScriptEnabled ? ['clipboard-read', 'clipboard-write'] : [] });
    const page = await context.newPage();
    try {
      await page.goto(base, { waitUntil: 'networkidle' });
      for (const [name, { output }] of Object.entries(tourExamples)) {
        const source = (await readFile(`site/examples/${name}.tether`, 'utf8')).trimEnd();
        const code = page.locator(`#${name}-code`);
        assert.equal(await code.isVisible(), true);
        assert.equal(await code.textContent(), source, `${name}: displayed source`);
        assert.equal(await page.locator(`#${name}-output`).textContent(), output);
        const link = page.locator(`a[href="examples/${name}.tether"]`);
        assert.equal(await link.isVisible(), true);
        const response = await context.request.get(new URL(await link.getAttribute('href'), base).href);
        assert.equal(response.status(), 200);
        assert.equal((await response.text()).trimEnd(), source);
        if (javaScriptEnabled) {
          await page.locator(`[data-copy="${name}-code"]`).click();
          assert.equal(await page.evaluate(() => navigator.clipboard.readText()), source);
        }
      }
      const helper = (await readFile('site/examples/helpers/math.tether', 'utf8')).trimEnd();
      assert.equal(await page.locator('#module-helper-code').textContent(), helper);
      assert.equal(await page.locator('a[href="examples/helpers/math.tether"]').isVisible(), true);
      assert.match(await page.locator('#toolkit .tour-notice').textContent(), /bypass capability grants/);
      assert.match(await page.locator('#ownership .tour-notice').textContent(), /alias safety is not finished/);
    } finally {
      await context.close();
    }
  }
}