const { writeFileSync } = require('node:fs');
const { join } = require('node:path');

// Keep the Node entry and its declaration files in the CommonJS package scope.
const dist = join(__dirname, '..', 'packages', 'sapling-wasm', 'dist');
for (const directory of ['browser', 'internal']) {
  writeFileSync(join(dist, directory, 'package.json'), '{"type":"module"}\n');
}
