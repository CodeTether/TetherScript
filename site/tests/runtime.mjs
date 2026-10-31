import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile, writeFile } from 'node:fs/promises';
import { spawnSync } from 'node:child_process';
import { examples } from '../js/example-data.js';
import { tourExamples } from '../js/tour-data.js';
import { installedBinary } from './installation.mjs';

/** Check installed-runtime outputs, retaining diagnostics even on a failed command. */
export async function checkRuntime(output) {
  const report = { level: 'static/local', commands: [], sources: [] };
  function execute(args, cwd = '.') {
    const result = spawnSync('tetherscript', args, { cwd, encoding: 'utf8', timeout: 15000 });
    report.commands.push({ args, cwd, status: result.status, signal: result.signal,
      stdout: result.stdout, stderr: result.stderr, error: result.error?.message });
    assert.equal(result.error, undefined, result.error?.message);
    assert.equal(result.status, 0, `tetherscript ${args.join(' ')}: ${result.stderr}`);
    return result.stdout.trimEnd();
  }
  try {
    report.installation = await installedBinary('tetherscript');
    report.version = execute(['--version']);
    const samples = { ...examples, ...tourExamples };
    const names = ['hello', ...Object.keys(samples)];
    for (const name of names) {
      const path = `site/examples/${name}.tether`;
      report.sources.push({ path, sha256: createHash('sha256').update(await readFile(path)).digest('hex') });
      execute(['check', path]);
    }
    execute(['check', 'site/serve.tether']);
    for (const backend of [[], ['--interp']]) {
      for (const name of names) {
        const filesystem = name === 'filesystem';
        const args = ['run', ...backend, ...(filesystem ? ['--grant-fs', 'examples'] : []),
          `${filesystem ? 'examples' : 'site/examples'}/${name}.tether`];
        const actual = execute(args, filesystem ? 'site' : '.');
        const expected = name === 'hello' ? 'Hello, tetherscript!' : samples[name].output;
        assert.equal(actual, expected, `${name} ${backend.length ? 'interpreter' : 'VM'}`);
      }
    }
    report.result = 'pass';
  } catch (error) {
    report.result = 'fail';
    report.error = String(error.stack || error);
    throw error;
  } finally {
    await writeFile(`${output}/runtime-report.json`, JSON.stringify(report, null, 2) + '\n');
  }
}