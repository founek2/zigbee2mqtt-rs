// What devices/index.md says of the port: coverage.json (./coverage.ts), with the biggest gaps
// as text.
import { type Coverage, readCoverage } from './coverage'

export interface PortCoverage extends Coverage {
  /** the vendor files with the most definitions left: `Yokis (6), Inovelli (5)` */
  biggest: string
}

declare const data: PortCoverage
export { data }

export default {
  watch: ['./coverage.json'],
  load(): PortCoverage {
    const coverage = readCoverage()
    const biggest = coverage.gaps
      .slice(0, 8)
      .map((g) => `${g.vendor} (${g.missing})`)
      .join(', ')
    return { ...coverage, biggest }
  },
}
