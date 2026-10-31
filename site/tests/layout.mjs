import assert from 'node:assert/strict';
import { writeFile } from 'node:fs/promises';

/** Check responsive layout, real navigation, keyboard focus, and browser errors. */
export async function checkLayout(browser, base, output, name, width, height) {
  const page = await browser.newPage({ viewport: { width, height }, reducedMotion: 'reduce' });
  const errors = [];
  page.on('pageerror', (error) => errors.push(String(error)));
  page.on('console', (message) => { if (message.type() === 'error') errors.push(message.text()); });
  try {
    await page.goto(base, { waitUntil: 'networkidle' });
    await page.locator('[data-copy="example-code"]:visible').waitFor();
    assert.equal(await page.locator('h1').count(), 1);
    assert.equal(await page.locator('html').getAttribute('lang'), 'en');
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true,
      await page.evaluate(() => JSON.stringify([...document.querySelectorAll('body *')]
        .filter((element) => element.getBoundingClientRect().right > innerWidth + 1)
        .map((element) => ({ tag: element.tagName, class: element.className, id: element.id })))));
    for (const href of await page.locator('a[href^="#"]').evaluateAll((links) => links.map((link) => link.getAttribute('href')))) {
      if (href !== '#') assert.equal(await page.locator(href).count(), 1, `anchor ${href}`);
    }
    await page.keyboard.press('Tab');
    assert.equal(await page.locator('.skip-link').evaluate((link) => link === document.activeElement), true);
    await page.keyboard.press('Enter');
    assert.equal(new URL(page.url()).hash, '#main');
    await page.evaluate(() => scrollTo(0, 0));
    if (width <= 760) {
      const toggle = page.locator('.menu-toggle');
      assert.equal(await page.locator('#navigation').isVisible(), false);
      await toggle.click();
      assert.equal(await toggle.getAttribute('aria-expanded'), 'true');
      await page.keyboard.press('Escape');
      assert.equal(await toggle.getAttribute('aria-expanded'), 'false');
      assert.equal(await toggle.evaluate((button) => button === document.activeElement), true);
      await toggle.click();
    }
    await page.locator('#navigation a[href="#examples"]').click();
    assert.equal(new URL(page.url()).hash, '#examples');
    if (width <= 760) assert.equal(await page.locator('#navigation').isVisible(), false);
    assert.deepEqual(errors, []);
  } finally {
    await page.evaluate(() => scrollTo(0, 0)).catch(() => {});
    await page.screenshot({ path: `${output}/${name}.png`, fullPage: true });
    await writeFile(`${output}/${name}-console.json`, JSON.stringify(errors, null, 2) + '\n');
    await page.close();
  }
}