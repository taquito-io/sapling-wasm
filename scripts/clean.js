const { rmSync } = require('node:fs');
const { join } = require('node:path');

const root = join(__dirname, '..');
const workspace = join(root, 'packages', 'sapling-wasm');
const options = { recursive: true, force: true, maxRetries: 3 };

const mode = process.argv[2];

if (mode === '--wasm-ignore-files') {
  // wasm-pack excludes its generated files from npm tarballs by default.
  for (const directory of ['pkg', 'pkg-web']) {
    rmSync(join(workspace, directory, '.gitignore'), { force: true });
  }
} else if (mode === undefined || mode === '--all') {
  for (const directory of ['dist', 'pkg', 'pkg-web']) {
    rmSync(join(workspace, directory), options);
  }
  if (mode === '--all') {
    rmSync(join(workspace, 'node_modules'), options);
    rmSync(join(root, 'node_modules'), options);
  }
} else {
  throw new Error(`Unknown clean option ${mode}`);
}
