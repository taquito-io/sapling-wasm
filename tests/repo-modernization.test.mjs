import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { execFileSync } from 'node:child_process';

const repoRoot = new URL('../', import.meta.url);

function readJson(relativePath) {
  return JSON.parse(readFileSync(new URL(relativePath, repoRoot), 'utf8'));
}

function readText(relativePath) {
  return readFileSync(new URL(relativePath, repoRoot), 'utf8');
}

test('sapling-wasm keeps the current runtime export surface', () => {
  const saplingSource = readText('packages/sapling-wasm/src/sapling.ts');
  const exportedFunctions = [...saplingSource.matchAll(/^\s*export\s+async\s+function\s+(\w+)/gm)].map((match) => match[1]);

  assert.deepEqual(exportedFunctions, [
    'initParameters',
    'getExtendedSpendingKey',
    'getExtendedFullViewingKey',
    'getProofAuthorizingKey',
    'getExtendedFullViewingKeyFromSpendingKey',
    'getOutgoingViewingKey',
    'getIncomingViewingKey',
    'getPaymentAddressFromViewingKey',
    'getNextPaymentAddressFromViewingKey',
    'getRawPaymentAddressFromIncomingViewingKey',
    'getDiversifiedFromRawPaymentAddress',
    'getPkdFromRawPaymentAddress',
    'withProvingContext',
    'randR',
    'createBindingSignature',
    'prepareSpendDescriptionWithSpendingKey',
    'prepareSpendDescriptionWithAuthorizingKey',
    'signSpendDescription',
    'prepareOutputDescription',
    'preparePartialOutputDescription',
    'deriveEphemeralPublicKey',
    'verifyCommitment',
    'computeNullifier',
    'merkleHash',
    'keyAgreement'
  ]);

  const packageJson = readJson('packages/sapling-wasm/package.json');
  assert.equal(packageJson.name, '@taquito/sapling-wasm');
  assert.equal(packageJson.main, 'dist/index.node.js');
  assert.equal(packageJson.module, 'dist/browser/index.js');
  assert.equal(packageJson.browser, 'dist/browser/index.js');
  assert.equal(packageJson.types, 'dist/index.d.ts');
});

test('published browser entry loads its Wasm asset through native ESM', async (t) => {
  const packageJson = readJson('packages/sapling-wasm/package.json');

  assert.deepEqual(packageJson.files, ['dist', 'pkg', 'pkg-web', 'README.md']);
  assert.deepEqual(packageJson.exports['.'], {
    types: './dist/index.d.ts',
    browser: './dist/browser/index.js',
    node: './dist/index.node.js',
    import: './dist/browser/index.js',
    require: './dist/index.node.js',
    default: './dist/browser/index.js'
  });

  const workspace = new URL('packages/sapling-wasm/', repoRoot);
  const wasmUrl = new URL('pkg-web/index_bg.wasm', workspace);
  const entry = new URL(packageJson.exports['.'].browser, workspace);
  assert.doesNotMatch(readFileSync(entry, 'utf8'), /module\.exports|\brequire\(|__webpack_require__/);
  // Native module resolution with local file access in place of an HTTP server.
  const fetchAsset = t.mock.method(globalThis, 'fetch', async (resource) => {
    const url = new URL(resource instanceof Request ? resource.url : resource);
    assert.equal(url.href, wasmUrl.href);
    return new Response(readFileSync(wasmUrl), { headers: { 'Content-Type': 'application/wasm' } });
  });

  const browser = await import(entry);
  const node = await import(new URL(packageJson.exports['.'].node, workspace));
  const seed = Uint8Array.from({ length: 32 }, (_, i) => i);
  const key = await node.getExtendedFullViewingKey(seed, 'm/1/2h');
  assert.deepEqual(await browser.getExtendedFullViewingKey(seed, 'm/1/2h'), key);
  assert.equal(fetchAsset.mock.callCount(), 1);
});

test('npm pack includes both wasm-pack payload directories', () => {
  const packOutput = execFileSync(
    'npm',
    ['pack', '--dry-run', '--json'],
    {
      cwd: new URL('packages/sapling-wasm/', repoRoot),
      encoding: 'utf8',
    }
  );
  // npm 11 returns an array and npm 12 keys the results by package name.
  const packages = Object.values(JSON.parse(packOutput));
  assert.equal(packages.length, 1);
  const [{ files }] = packages;
  const packedPaths = files.map(({ path }) => path);

  assert.ok(packedPaths.includes('dist/browser/index.js'));
  assert.ok(packedPaths.includes('dist/browser/sapling.js'));
  assert.match(packedPaths.join('\n'), /pkg\/index_bg\.wasm/);
  assert.match(packedPaths.join('\n'), /pkg-web\/index\.js/);
  assert.match(packedPaths.join('\n'), /pkg-web\/index_bg\.wasm/);
});

test('repo uses a workspace-based JS toolchain and GitHub npm release flow', () => {
  const rootPackageJson = readJson('package.json');

  assert.deepEqual(rootPackageJson.workspaces, ['packages/sapling-wasm']);
  assert.match(rootPackageJson.scripts.build, /npm run -w @taquito\/sapling-wasm build/);
  assert.match(rootPackageJson.scripts.test, /npm run test:repo && npm run test:rust/);
  assert.match(rootPackageJson.scripts['test:repo'], /npm run build && node --test/);

  const ciWorkflow = readText('.github/workflows/main.yml');
  assert.match(ciWorkflow, /branches:\s*\n\s*-\s*main/);

  const releaseWorkflow = readText('.github/workflows/release.yml');
  assert.match(releaseWorkflow, /npm publish --workspaces --tag "\$\{DIST_TAG\}" --provenance --access public/);

  const rehearsalWorkflow = readText('.github/workflows/release_rehearsal.yml');
  assert.match(rehearsalWorkflow, /npm publish --workspaces --dry-run --tag "\$\{DIST_TAG\}" --access public/);
});

test('repo no longer carries mobile-wrapper packaging and release artifacts', () => {
  assert.equal(existsSync(new URL('packages/sapling-android', repoRoot)), false);
  assert.equal(existsSync(new URL('packages/sapling-ios', repoRoot)), false);
  assert.equal(existsSync(new URL('containers/android', repoRoot)), false);
  assert.equal(existsSync(new URL('Package.swift', repoRoot)), false);
  assert.equal(existsSync(new URL('jitpack.yml', repoRoot)), false);
  assert.equal(existsSync(new URL('.gitlab-ci.yml', repoRoot)), false);
});
