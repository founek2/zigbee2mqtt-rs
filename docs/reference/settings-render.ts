// The settings reference (reference/settings), from settings.json: every setting of
// configuration.yaml with the doc comment of its field in the Rust source
// (`zigbee2mqtt-rs print-definition --settings`, crates/app/src/config).
import fs from 'node:fs'
import path from 'node:path'

export interface Setting {
  /** `advanced.log_output`; a map's entries as `devices.<ieee>` */
  path: string
  /** `object` for a section */
  kind: string
  doc: string
  default?: unknown
  /** the lowest value allowed */
  minimum?: number
  /** the highest value allowed */
  maximum?: number
  /** a change takes effect after a restart */
  restart: boolean
  /** the ZIGBEE2MQTT_CONFIG_* variable that overrides it */
  env?: string
  status: 'supported' | 'own' | 'unsupported'
}

export function readSettings(dir: string): Setting[] {
  const file = path.join(dir, 'settings.json')
  if (!fs.existsSync(file)) {
    console.warn(
      `${file} is missing, the settings reference is empty. Generate it with\n` +
        '  ci/docs-data.sh reference',
    )
    return []
  }
  return JSON.parse(fs.readFileSync(file, 'utf8'))
}

/** The anchor of a setting: `advanced-log_output`, `devices-ieee-friendly_name`. */
function anchor(p: string): string {
  return p.replace(/[<>]/g, '').replace(/\./g, '-')
}

/** Inline code that may contain backticks. */
function code(s: string): string {
  const fence = s.includes('`') ? '``' : '`'
  return `${fence}${s}${fence}`
}

function defaultValue(s: Setting): string {
  if (s.default === undefined || s.default === null) return 'not set'
  if (typeof s.default === 'string') return s.default === '' ? '`""`' : code(s.default)
  return code(JSON.stringify(s.default))
}

function parent(p: string): string {
  const i = p.lastIndexOf('.')
  return i < 0 ? '' : p.slice(0, i)
}

function key(p: string): string {
  return p.slice(p.lastIndexOf('.') + 1)
}

/** Facts of a setting, one line: type, default, restart, variable. */
function facts(s: Setting): string {
  const parts = [`**Type:** ${s.kind}`]
  if (!s.path.endsWith('<option>')) parts.push(`**Default:** ${defaultValue(s)}`)
  if (s.minimum !== undefined && s.maximum !== undefined) {
    parts.push(`**Range:** ${code(String(s.minimum))} to ${code(String(s.maximum))}`)
  } else if (s.minimum !== undefined) {
    parts.push(`**Minimum:** ${code(String(s.minimum))}`)
  } else if (s.maximum !== undefined) {
    parts.push(`**Maximum:** ${code(String(s.maximum))}`)
  }
  if (s.restart) parts.push('**Restart required**')
  if (s.env) parts.push(`**Variable:** ${code(s.env)}`)
  return parts.join(' · ')
}

function heading(s: Setting): string {
  const level = s.path.includes('.') ? '###' : '##'
  const own = s.status === 'own' ? ' <Badge type="tip" text="zigbee2mqtt-rs only" />' : ''
  return `${level} ${code(s.path)}${own} {#${anchor(s.path)}}`
}

export function renderSettings(settings: Setting[]): string {
  const unsupported = new Map<string, string[]>()
  for (const s of settings.filter((s) => s.status === 'unsupported')) {
    const list = unsupported.get(parent(s.path)) ?? []
    list.push(code(key(s.path)))
    unsupported.set(parent(s.path), list)
  }
  const out = [
    '# Settings reference',
    '',
    'Every setting of `configuration.yaml` that zigbee2mqtt-rs reads, generated from its source code.',
    'How settings are read, overridden by environment variables and changed at run time:',
    '[Configuration](../guide/configuration.md).',
    '',
    '- **Default**: the value used when the setting is missing.',
    '- **Restart required**: a change (in the file, the web UI or `bridge/request/options`) takes',
    '  effect after a restart; other settings change right away.',
    '- **Variable**: the `ZIGBEE2MQTT_CONFIG_*` environment variable that overrides the setting.',
    '- <Badge type="tip" text="zigbee2mqtt-rs only" />: not a zigbee2mqtt setting.',
    '- **Not supported**: zigbee2mqtt settings that are read (and shown in `bridge/info`) but have',
    '  no effect.',
    '',
  ]
  for (const s of settings) {
    if (s.status === 'unsupported') continue
    // a map's entry (`devices.<ieee>`) is described by the map
    if (s.kind === 'object' && s.doc === '') continue
    out.push(heading(s), '')
    if (s.doc) out.push(s.doc, '')
    if (s.kind !== 'object') out.push(facts(s), '')
    else if (s.env) out.push(`**Variable:** ${code(s.env)} (the whole object, as JSON)`, '')
    const missing = unsupported.get(s.path)
    if (missing) out.push(`**Not supported:** ${missing.join(', ')}.`, '')
  }
  return out.join('\n')
}
