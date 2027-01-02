// Where a definition comes from: `origin` of docs/verified.yaml (`zigbee2mqtt`, `zha`, or another
// source in words), one or several, as devices.json lists them.

/** The sources named by a keyword, with the project a definition is taken from. */
const SOURCES: Record<string, { label: string; url: string }> = {
  zigbee2mqtt: { label: 'zigbee2mqtt', url: 'https://github.com/Koenkk/zigbee-herdsman-converters' },
  zha: { label: 'ZHA', url: 'https://github.com/zigpy/zha-device-handlers' },
}

/** The short name of an origin in the device list: `zigbee2mqtt`, `ZHA` or `other`. */
export function originLabel(origin: string): string {
  return SOURCES[origin]?.label ?? 'other'
}

/** An origin on a device page: a link to the source's project, or the text saying what it is. */
export function originMarkdown(origin: string, text: (s: string) => string): string {
  const source = SOURCES[origin]
  return source ? `[${source.label}](${source.url})` : text(origin)
}

/** Whether zigbee2mqtt has the device (its definition is ported). */
export function inZigbee2mqtt(origins: string[]): boolean {
  return origins.includes('zigbee2mqtt')
}
