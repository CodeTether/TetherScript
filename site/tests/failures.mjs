import assert from 'node:assert/strict';

/** Fault injection only: failed fetch, stale response, and clipboard recovery. */
export async function checkFailures(browser, base) {
  const page = await browser.newPage();
  try {
    await page.goto(base, { waitUntil: 'networkidle' });
    const original = await page.locator('#example-code').textContent();
    const announcement = await page.locator('#example-status').textContent();
    await page.route('**/examples/async.tether', (route) => route.fulfill({ status: 503, body: 'injected failure' }));
    await page.locator('[data-example="async"]').click();
    await page.locator('#example-error:visible').waitFor();
    assert.equal(await page.locator('#example-code').textContent(), original);
    assert.equal(await page.locator('#example-filename').textContent(), 'ownership.tether');
    assert.equal(await page.locator('[data-example="ownership"]').getAttribute('aria-pressed'), 'true');
    assert.equal(await page.locator('#example-status').textContent(), announcement);
    assert.match(await page.locator('#example-error').textContent(), /Could not load async\.tether/);
    const download = page.locator('#example-error a');
    assert.equal(await download.getAttribute('href'), 'examples/async.tether');
    assert.equal(await download.textContent(), 'Download async.tether');
    await page.unroute('**/examples/async.tether');
    let release;
    const gate = new Promise((resolve) => { release = resolve; });
    await page.route('**/examples/async.tether', async (route) => { await gate; await route.continue(); });
    const delayed = page.waitForRequest('**/examples/async.tether');
    await page.locator('[data-example="async"]').click();
    await delayed;
    await page.locator('[data-example="filesystem"]').click();
    await page.waitForFunction(() => document.querySelector('#example-filename').textContent === 'filesystem.tether');
    assert.equal(await page.locator('#example-error').isVisible(), false);
    const stale = page.waitForResponse('**/examples/async.tether');
    release();
    await stale;
    await page.waitForLoadState('networkidle');
    assert.equal(await page.locator('#example-filename').textContent(), 'filesystem.tether');
    assert.equal(await page.locator('#example-status').textContent(), 'Showing filesystem.tether.');
    assert.equal(await page.locator('[data-example="filesystem"]').getAttribute('aria-pressed'), 'true');
    await page.evaluate(() => Object.defineProperty(navigator, 'clipboard', {
      configurable: true, value: { writeText: () => Promise.reject(new Error('injected denial')) },
    }));
    await page.locator('[data-copy="example-code"]').click();
    await page.getByRole('status').filter({ hasText: 'Clipboard unavailable' }).waitFor();
    assert.equal(await page.locator('#example-code').isVisible(), true);
    assert.equal(await page.locator('[data-copy="example-code"]').isEnabled(), true);
    await page.evaluate(() => { navigator.clipboard.writeText = async (text) => { window.copiedAfterDenial = text; }; });
    await page.locator('[data-copy="example-code"]').click();
    await page.locator('#copy-status').filter({ hasText: 'Code copied to clipboard.' }).waitFor();
    assert.equal(await page.evaluate(() => window.copiedAfterDenial), await page.locator('#example-code').textContent());
  } finally {
    await page.close();
  }
}