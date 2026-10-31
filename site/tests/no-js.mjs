import assert from 'node:assert/strict';

/** Verify navigation, readable examples, and downloads without page JavaScript. */
export async function checkNoJs(browser, base, output) {
  const context = await browser.newContext({ javaScriptEnabled: false, viewport: { width: 390, height: 844 } });
  const page = await context.newPage();
  try {
    await page.goto(base, { waitUntil: 'networkidle' });
    assert.equal(await page.locator('#navigation').isVisible(), true);
    assert.equal(await page.locator('.menu-toggle').isVisible(), false);
    assert.equal(await page.locator('.example-tabs').isVisible(), false);
    for (const button of await page.locator('[data-copy]').all()) {
      assert.equal(await button.isVisible(), false);
    }
    assert.equal(await page.locator('noscript').isVisible(), true);
    assert.match(await page.locator('#example-code').textContent(), /consume\(move items\)/);
    for (const name of ['hello', 'ownership', 'async', 'filesystem']) {
      const links = page.locator(`a[href="examples/${name}.tether"]`);
      assert.ok(await links.count() > 0, `${name}: downloadable example`);
      for (const link of await links.all()) {
        assert.equal(await link.isVisible(), true);
        const response = await context.request.get(new URL(await link.getAttribute('href'), base).href);
        assert.equal(response.status(), 200);
        assert.match(await response.text(), /fn main\(\)/);
      }
    }
    await page.screenshot({ path: `${output}/no-javascript.png`, fullPage: true });
    await page.locator('#navigation a[href="#hosting"]').click();
    assert.equal(new URL(page.url()).hash, '#hosting');
  } finally {
    await context.close();
  }
}