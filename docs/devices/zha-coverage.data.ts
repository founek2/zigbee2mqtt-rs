// What devices/index.md says of ZHA's devices: zha-coverage.json (./coverage.ts), with the
// biggest gaps as text.
import { type ZhaCoverage, readZhaCoverage } from './coverage'

export interface ZhaPortCoverage extends ZhaCoverage {
  /** the vendor folders with the most devices left: `shelly (8), tuya (7)` */
  biggest: string
}

declare const data: ZhaPortCoverage
export { data }

export default {
  watch: ['./zha-coverage.json'],
  load(): ZhaPortCoverage {
    const coverage = readZhaCoverage()
    const biggest = coverage.gaps
      .slice(0, 8)
      .map((g) => `${g.vendor} (${g.missing})`)
      .join(', ')
    return { ...coverage, biggest }
  },
}
