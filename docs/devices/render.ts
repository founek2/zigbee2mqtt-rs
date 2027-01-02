// The page of a supported device, rendered from its entry of devices.json (written by
// `zigbee2mqtt-rs print-definition --site`). The texts of the exposes and options follow zigbee2mqtt.io's
// device pages.

import { inZigbee2mqtt, originLabel, originMarkdown } from './origin'
import fs from 'node:fs'
import path from 'node:path'
import { repoLink } from '../.vitepress/version'

export interface Fingerprint {
  model_id?: string
  manufacturer_name?: string
  device_type?: string
}

export interface WhiteLabel {
  vendor: string
  model: string
  description: string
  fingerprint: Fingerprint[]
}

export interface Expose {
  type: string
  name?: string
  label?: string
  property?: string
  description?: string
  access?: number
  endpoint?: string
  unit?: string
  value_min?: number
  value_max?: number
  value_step?: number
  value_on?: unknown
  value_off?: unknown
  value_toggle?: unknown
  values?: unknown[]
  presets?: { name: string; value: unknown; description?: string }[]
  features?: Expose[]
  item_type?: Expose
  length_min?: number
  length_max?: number
}

export interface Device {
  slug: string
  model: string
  vendor: string
  description: string
  white_label: WhiteLabel[]
  zigbee_model: string[]
  fingerprint: Fingerprint[]
  exposes: Expose[]
  options: Expose[]
  supports_ota: boolean
  script: string
  state: string
  verified: string
  date: string
  /** where the definition comes from: `zigbee2mqtt`, `zha` or another source in words (./origin.ts) */
  origin: string[]
}

/** devices.json next to this file; none (with a warning) when it hasn't been generated. */
export function readDevices(dir: string): Device[] {
  const file = path.join(dir, 'devices.json')
  if (!fs.existsSync(file)) {
    console.warn(
      `${file} is missing, the device pages are left out. Generate it with\n` +
        '  ci/docs-data.sh devices',
    )
    return []
  }
  return JSON.parse(fs.readFileSync(file, 'utf8'))
}

const ACCESS_STATE = 1
const ACCESS_SET = 2
const ACCESS_GET = 4

/** Text that markdown or Vue would otherwise read as markup. */
function text(s: string): string {
  return s
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/\|/g, '\\|')
    .replace(/\{\{/g, '&#123;&#123;')
}

function code(v: unknown): string {
  const s = typeof v === 'string' ? v : JSON.stringify(v)
  return '`' + s.replace(/`/g, "'") + '`'
}

function title(e: Expose): string {
  if (e.label) return e.label
  if (e.name) return e.name
  return e.type.charAt(0).toUpperCase() + e.type.slice(1)
}

/** What zigbee2mqtt.io says about reading and writing a property. */
function accessText(e: Expose): string[] {
  const property = e.property ?? e.name ?? ''
  const access = e.access ?? 0
  const lines: string[] = []
  if (access & ACCESS_STATE) {
    lines.push(`Value can be found in the published state on the ${code(property)} property.`)
  }
  if (access & ACCESS_GET) {
    lines.push(
      'To read (`/get`) the value publish a message to topic `zigbee2mqtt/FRIENDLY_NAME/get` ' +
        `with payload ${code(`{"${property}": ""}`)}.`,
    )
  } else {
    lines.push('It\'s not possible to read (`/get`) this value.')
  }
  if (access & ACCESS_SET) {
    lines.push(
      'To write (`/set`) a value publish a message to topic `zigbee2mqtt/FRIENDLY_NAME/set` ' +
        `with payload ${code(`{"${property}": NEW_VALUE}`)}.`,
    )
  } else {
    lines.push('It\'s not possible to write (`/set`) this value.')
  }
  return lines
}

/** The values a generic expose takes. */
function valueText(e: Expose): string[] {
  const lines: string[] = []
  switch (e.type) {
    case 'numeric': {
      if (e.value_min !== undefined) lines.push(`The minimal value is ${code(e.value_min)}.`)
      if (e.value_max !== undefined) lines.push(`The maximum value is ${code(e.value_max)}.`)
      if (e.value_step !== undefined) lines.push(`The step is ${code(e.value_step)}.`)
      if (e.unit) lines.push(`The unit of this value is ${code(e.unit)}.`)
      for (const p of e.presets ?? []) {
        lines.push(
          `Preset ${code(p.name)}: ${code(p.value)}` + (p.description ? ` (${text(p.description)})` : '') + '.',
        )
      }
      break
    }
    case 'binary': {
      const property = e.property ?? e.name ?? ''
      lines.push(
        `If value equals ${code(e.value_on)} ${property} is ON, if ${code(e.value_off)} OFF.`,
      )
      break
    }
    case 'enum':
      lines.push(`The possible values are: ${(e.values ?? []).map(code).join(', ')}.`)
      break
    case 'text':
      lines.push('The value is a text.')
      break
    case 'list':
      if (e.length_min !== undefined || e.length_max !== undefined) {
        lines.push(
          `The list has ${e.length_min ?? 0} to ${e.length_max ?? 'any number of'} items.`,
        )
      }
      break
  }
  return lines
}

function featureLine(e: Expose): string {
  const name = e.property ?? e.name ?? e.type
  const parts = [`**${code(name)}** (${e.type})`]
  if (e.description) parts.push(text(e.description))
  const details = [...valueText(e), ...(e.features ? [] : accessText(e))]
  return `- ${parts.join(': ')}. ${details.join(' ')}`.replace(/\.\. /g, '. ')
}

function exposeSection(e: Expose): string {
  const heading = `### ${text(title(e))} (${e.type})` + (e.endpoint ? ` on endpoint ${code(e.endpoint)}` : '')
  const out = [heading, '']
  if (e.description) out.push(text(e.description), '')
  if (e.features?.length) {
    out.push('Features:', '')
    for (const f of e.features) {
      out.push(featureLine(f))
      for (const sub of f.features ?? []) out.push('  ' + featureLine(sub))
    }
    out.push('')
  } else {
    out.push([...valueText(e), ...accessText(e)].join(' '), '')
  }
  return out.join('\n')
}

function optionLine(o: Expose): string {
  const name = o.property ?? o.name ?? ''
  const details = valueText(o).join(' ')
  return `- ${code(name)}: ${o.description ? text(o.description) : ''}${details ? ' ' + details : ''}`
}

function fingerprintTable(fingerprints: Fingerprint[]): string[] {
  const lines = ['| Model ID | Manufacturer name |', '| --- | --- |']
  for (const f of fingerprints) {
    lines.push(
      `| ${f.model_id ? code(f.model_id) : 'any'} | ${f.manufacturer_name ? code(f.manufacturer_name) : 'any'} |`,
    )
  }
  return lines
}

/** The rows on the port: where the definition comes from, and zigbee2mqtt's page of the device
 * when it has one. */
function portRows(d: Device): string[] {
  const complete = d.state === '✅'
  const verified = `on ${d.date}, verified on hardware: ${text(d.verified)}`
  const origins = d.origin.map((o) => originMarkdown(o, text)).join(', ')
  const ported = d.origin.some((o) => originLabel(o) !== 'other')
  const done = ported ? 'ported' : 'added'
  const rows = [
    `| zigbee2mqtt-rs | ${complete ? `✅ ${done}` : `${d.state} partly ${done}`} ${verified} |`,
    `| Origin | ${origins} |`,
  ]
  if (inZigbee2mqtt(d.origin)) {
    rows.push(`| zigbee2mqtt | [${text(d.model)}](https://www.zigbee2mqtt.io/devices/${d.slug}.html) |`)
  } else {
    rows.push('| zigbee2mqtt | not supported there |')
  }
  return rows
}

/** The markdown of a device page; `notes` are hand-written notes, when there are some. */
export function renderDevice(d: Device, notes?: string): string {
  const name = `${d.vendor} ${d.model}`
  const out: string[] = [`# ${text(name)}`, '', text(d.description), '']
  out.push(
    '| | |',
    '| --- | --- |',
    `| Model | ${code(d.model)} |`,
    `| Vendor | ${text(d.vendor)} |`,
    `| Description | ${text(d.description)} |`,
    `| Exposes | ${d.exposes.map((e) => text(e.property ?? e.name ?? e.type)).join(', ')} |`,
    `| OTA updates | ${d.supports_ota ? 'supported' : 'no'} |`,
    `| Definition | [${text(d.script)}](${repoLink(`crates/devices/definitions/${d.script}`)}) |`,
    ...portRows(d),
    '',
  )

  if (d.white_label.length) {
    out.push('## White labels', '', 'The same device is also sold as:', '')
    for (const w of d.white_label) {
      const told = w.fingerprint.length
        ? ' (recognized by ' +
          w.fingerprint
            .map((f) => [f.model_id, f.manufacturer_name].filter(Boolean).map(code).join(' / '))
            .join(', ') +
          ')'
        : ''
      out.push(`- ${text(w.vendor)} ${code(w.model)}: ${text(w.description)}${told}`)
    }
    out.push('')
  }

  out.push(
    '## How the device is recognized',
    '',
    'A device gets this definition when its model ID and manufacturer name (shown on the device\'s ' +
      '*About* page in the frontend, `model_id` and `manufacturer` in `bridge/devices`) match.',
    '',
  )
  if (d.zigbee_model.length) {
    out.push(`Model IDs: ${d.zigbee_model.map(code).join(', ')}.`, '')
  }
  if (d.fingerprint.length) {
    out.push('Fingerprints:', '', ...fingerprintTable(d.fingerprint), '')
  }

  if (notes) out.push('## Notes', '', notes.trim(), '')

  if (d.options.length) {
    out.push(
      '## Options',
      '',
      '[How to use device type specific configuration](https://www.zigbee2mqtt.io/guide/configuration/devices-groups.html#specific-device-options)',
      '',
      ...d.options.map(optionLine),
      '',
    )
  }

  out.push('## Exposes', '', ...d.exposes.map(exposeSection))
  return out.join('\n')
}
