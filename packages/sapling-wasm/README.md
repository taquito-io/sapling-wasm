# Sapling Wasm

[![npm](https://img.shields.io/npm/v/%40taquito%2Fsapling-wasm?color=brightgreen)](https://www.npmjs.com/package/@taquito/sapling-wasm)

A Wasm wrapper around [Zcash Rust crates](https://github.com/zcash/librustzcash), published as part of the Taquito package namespace.

The published package name is `@taquito/sapling-wasm`.

## Install

To add the JavaScript Sapling library into your project:

```bash
npm install --save @taquito/sapling-wasm
```

## Examples

```ts
import * as bip39 from 'bip39'
import * as sapling from '@taquito/sapling-wasm'
import { SaplingPaymentAddress } from '@taquito/sapling-wasm'

const mnemonic: string = bip39.generateMnemonic()
const seed: Uint8Array = await bip39.mnemonicToSeed(mnemonic, '')
const derivationPath: string = 'm/'

// create an extended spending key
const spendingKey: Uint8Array = await sapling.getExtendedSpendingKey(seed, derivationPath)
console.log('spendingKey =', Buffer.from(spendingKey).toString('hex'))

// create an extended full viewing key
const viewingKey: Uint8Array = await sapling.getExtendedFullViewingKey(seed, derivationPath)
console.log('viewingKey =', Buffer.from(viewingKey).toString('hex'))

// get default address
const address: SaplingPaymentAddress = await sapling.getPaymentAddressFromViewingKey(viewingKey)
console.log(
  'address.index =', Buffer.from(address.index).toString('hex'),
  'address.raw =', Buffer.from(address.raw).toString('hex')
)
```

More advanced examples can be found in `./examples`.

## Input compatibility

Pass `address.index` directly to either payment address lookup. It is an 11-byte
little-endian value. If you reversed those bytes to work around earlier versions,
remove that reversal. Numeric indices, hex strings and shorter byte arrays keep
their previous meaning. Hex strings and shorter arrays are big-endian.

Key derivation accepts `m` and `m/` for the master key. Child paths such as
`m/1/2h` use decimal indices from 0 through 2147483647 with an optional `h` or
apostrophe for hardening. Empty child components, including a trailing slash
after a child, are rejected. When restoring an existing account, verify the
derived address against a known address before using a corrected path.

`merkleHash` accepts integer depths from 0 through 62, including decimal and
`0x`-prefixed hexadecimal strings. Fractional or partially parsed depths now fail.

## Development

```bash
npm run build
```
