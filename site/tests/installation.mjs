import { access, readFile, realpath } from 'node:fs/promises';
import { constants } from 'node:fs';
import { createHash } from 'node:crypto';
import { delimiter, join, resolve } from 'node:path';

/** Fingerprint the executable selected from PATH without compiling or replacing it. */
export async function installedBinary(name) {
  const extensions = process.platform === 'win32'
    ? (process.env.PATHEXT || '.EXE;.CMD;.BAT').split(';') : [''];
  for (const directory of (process.env.PATH || '').split(delimiter)) {
    for (const extension of extensions) {
      const path = resolve(join(directory, name + extension));
      try {
        await access(path, constants.X_OK);
      } catch {
        continue;
      }
      const target = await realpath(path);
      return { name, path, target,
        sha256: createHash('sha256').update(await readFile(target)).digest('hex') };
    }
  }
  throw new Error(`Installed executable not found on PATH: ${name}`);
}