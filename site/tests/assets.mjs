import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile, writeFile } from 'node:fs/promises';

/** Compare HTTP responses with source, including downloadable examples. */
export async function checkAssets(browser, base, output) {
  const context = await browser.newContext();
  const paths = ['', 'index.html', 'serve.tether', 'assets/mark.svg', 'examples/hello.tether',
    'examples/ownership.tether', 'examples/async.tether', 'examples/filesystem.tether',
    'examples/message.txt', 'js/main.js', 'js/navigation.js', 'js/examples.js',
    'js/example-data.js', 'js/clipboard.js', 'styles/base.css', 'styles/layout.css',
    'styles/components.css', 'styles/responsive.css', 'styles/mobile.css', 'styles/tour.css',
    'examples/syntax.tether', 'examples/functions.tether', 'examples/borrowing.tether',
    'examples/errors.tether', 'examples/modules.tether', 'examples/helpers/math.tether'];
  const responses = [];
  try {
    for (const path of paths) {
      const response = await context.request.get(new URL(path, base).href);
      const body = await response.body();
      responses.push({ path, status: response.status(), type: response.headers()['content-type'],
        bytes: body.length, sha256: createHash('sha256').update(body).digest('hex') });
      assert.equal(response.status(), 200, path);
      const source = await readFile(`site/${path || 'index.html'}`);
      assert.equal(responses.at(-1).sha256, createHash('sha256').update(source).digest('hex'),
        `stale or incorrect asset: ${path || '/'}; restart site/serve.tether to refresh cached assets`);
      if (!path || path.endsWith('.html')) assert.match(response.headers()['content-type'], /text\/html/);
      if (path.endsWith('.svg')) assert.match(response.headers()['content-type'], /image\/svg\+xml/);
      if (path.endsWith('.js')) assert.match(response.headers()['content-type'], /javascript/);
      if (path.endsWith('.css')) assert.match(response.headers()['content-type'], /text\/css/);
    }
    const missing = await context.request.get(new URL('missing-landing-asset.tether', base).href);
    responses.push({ path: 'missing-landing-asset.tether', status: missing.status() });
    assert.equal(missing.status(), 404, 'missing assets must not return the homepage');
  } finally {
    await writeFile(`${output}/http-assets.json`, JSON.stringify(responses, null, 2) + '\n');
    await context.close();
  }
}