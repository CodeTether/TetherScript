import { createHash } from 'node:crypto';
import { readdir, readFile, writeFile } from 'node:fs/promises';
import { execFileSync } from 'node:child_process';

/** Retain site source identity without treating a dirty checkout as a release. */
export async function recordSource(output) {
  const files = [];
  async function visit(directory) {
    const entries = await readdir(directory, { withFileTypes: true });
    entries.sort((left, right) => left.name.localeCompare(right.name, 'en'));
    for (const entry of entries) {
      const path = `${directory}/${entry.name}`;
      if (entry.isDirectory()) await visit(path);
      else if (entry.isFile()) {
        const bytes = await readFile(path);
        files.push({ path, bytes: bytes.length,
          sha256: createHash('sha256').update(bytes).digest('hex') });
      }
    }
  }
  await visit('site');
  const report = { level: 'static/local', captured: new Date().toISOString(),
    baseRevision: execFileSync('git', ['rev-parse', 'HEAD'], { encoding: 'utf8' }).trim(),
    workingTree: execFileSync('git', ['status', '--porcelain', '--untracked-files=all',
      '--', 'site', 'Cargo.toml', 'Cargo.lock'], { encoding: 'utf8' }), files,
    releaseProof: false };
  await writeFile(`${output}/source-report.json`, JSON.stringify(report, null, 2) + '\n');
  return { baseRevision: report.baseRevision, manifest: 'source-report.json', releaseProof: false };
}