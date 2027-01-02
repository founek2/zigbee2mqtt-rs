// How many of zigbee-herdsman-converters' definitions are ported: coverage.json next to this
// file, written by `zigbee2mqtt-rs print-definition --coverage` (ci/docs-data.sh devices).

import fs from 'node:fs'
import path from 'node:path'

export interface Gap {
  file: string
  vendor: string
  missing: number
}

export interface Coverage {
  herdsman_version: string
  /** zigbee-herdsman-converters' definitions */
  herdsman: number
  /** ... with a script */
  ported: number
  missing: number
  /** `ported / herdsman` in percent, one decimal */
  percent: string
  /** the bundled definitions, own devices and white labels with a script included */
  definitions: number
  brands: number
  files_partial: number
  files_untouched: number
  /** the vendor files with definitions left, the most left first */
  gaps: Gap[]
}

const file = path.join(path.dirname(new URL(import.meta.url).pathname), 'coverage.json')

/** coverage.json; a stand-in of zeros (with a warning) when it hasn't been generated. */
export function readCoverage(): Coverage {
  if (!fs.existsSync(file)) {
    console.warn(`${file} is missing, the device counts are 0. Generate it with\n  ci/docs-data.sh devices`)
    return {
      herdsman_version: '?',
      herdsman: 0,
      ported: 0,
      missing: 0,
      percent: '0.0',
      definitions: 0,
      brands: 0,
      files_partial: 0,
      files_untouched: 0,
      gaps: [],
    }
  }
  return JSON.parse(fs.readFileSync(file, 'utf8'))
}

/**
 * `text` with each `{coverage.<field>}` replaced by the field's value (`{coverage.definitions}`
 * device definitions), for a page's frontmatter, which isn't rendered by Vue.
 */
export function fillCoverage(text: string, coverage: Coverage): string {
  return text.replace(/\{coverage\.(\w+)\}/g, (all, key: string) => {
    const value = (coverage as unknown as Record<string, unknown>)[key]
    return typeof value === 'number' || typeof value === 'string' ? String(value) : all
  })
}

export interface ZhaGap {
  vendor: string
  missing: number
}

export interface ZhaCoverage {
  zha_quirks_version: string
  /** the devices (manufacturer, model) of ZHA's quirks */
  zha: number
  /** ... that a definition matches */
  supported: number
  missing: number
  /** `supported / zha` in percent, one decimal */
  percent: string
  /** the vendor folders of zha-quirks with devices left, the most left first */
  gaps: ZhaGap[]
}

const zhaFile = path.join(path.dirname(new URL(import.meta.url).pathname), 'zha-coverage.json')

/** zha-coverage.json, written by `zigbee2mqtt-rs print-definition --zha-coverage`; a stand-in of
 * zeros (with a warning) when it hasn't been generated. */
export function readZhaCoverage(): ZhaCoverage {
  if (!fs.existsSync(zhaFile)) {
    console.warn(`${zhaFile} is missing, the ZHA counts are 0. Generate it with\n  ci/docs-data.sh devices`)
    return { zha_quirks_version: '?', zha: 0, supported: 0, missing: 0, percent: '0.0', gaps: [] }
  }
  return JSON.parse(fs.readFileSync(zhaFile, 'utf8'))
}
