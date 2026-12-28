import { WasmSapling } from '../types.js'
import { bytesFrom } from '../utils.js'

export function __wasm__merkleHashForDepth(
  sapling: WasmSapling,
  depth: string | number,
  lhs: Uint8Array | string,
  rhs: Uint8Array | string
): Uint8Array {
  let depthNum = depth
  if (typeof depth === 'string') {
    const value = depth.trim().replace(/^\+/, '')
    depthNum = /^(?:[0-9]+|0[xX][0-9a-fA-F]+)$/.test(value) ? Number(value) : NaN
  }
  if (typeof depthNum !== 'number' || !Number.isInteger(depthNum) || depthNum < 0 || depthNum > 62) {
    throw new RangeError('Merkle depth must be an integer from 0 to 62')
  }

  const lhsBytes: Uint8Array = bytesFrom(lhs)
  const rhsBytes: Uint8Array = bytesFrom(rhs)

  return sapling.merkleHash(depthNum, lhsBytes, rhsBytes)
}
