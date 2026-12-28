import { WasmSapling } from '../types.js'
import { bytesFrom } from '../utils.js'

export function __wasm__xsk(sapling: WasmSapling, seed: Uint8Array | string, derivationPath: string): Uint8Array {
  const seedBytes: Uint8Array = bytesFrom(seed, 'seed', '`Uint8Array` or hex string')

  return sapling.xsk(seedBytes, derivationPath)
}
