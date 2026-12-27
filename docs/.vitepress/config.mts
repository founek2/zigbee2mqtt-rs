import fs from 'node:fs'
import path from 'node:path'
import { defineConfig } from 'vitepress'
import { repo, repoLink, versionLabel, versionLink } from './version'
import { fillCoverage, readCoverage } from '../devices/coverage'

/** The published site, with a trailing slash: canonical URLs, the sitemap, the social card. */
const site = 'https://founek2.github.io/zigbee2mqtt-rs/'
const title = 'zigbee2mqtt-rs'
const description =
  'zigbee2mqtt in Rust: the same MQTT and WebSocket API in a single small binary using a few MB of memory'
/** Shown when a page is shared (Open Graph, X / Twitter): 1200 x 630. */
const socialImage = `${site}og-image.png`

/** The URL of a page from its path in docs/ (`guide/ota.md`, `devices/index.md`). */
function pageUrl(relativePath: string): string {
  return site + relativePath.replace(/(^|\/)index\.md$/, '$1').replace(/\.md$/, '')
}

/** `--help` of the getting started page, generated (`npm run reference`, ci/docs-data.sh); a stand-in when it isn't. */
const helpFile = path.join(__dirname, '../guide/help.txt')
if (!fs.existsSync(helpFile)) {
  const generate = 'ci/docs-data.sh reference'
  console.warn(`${helpFile} is missing, the command line help is left out. Generate it with\n  ${generate}`)
  fs.writeFileSync(helpFile, `(generate with: ${generate})\n`)
}

/** coverage.json, read once (`{coverage.<field>}` of the pages' frontmatter). */
let readOnce: ReturnType<typeof readCoverage> | undefined
function coverage() {
  readOnce ??= readCoverage()
  return readOnce
}

/** Pages of docs/ that are working notes, not part of the site. */
const internal = [
  'architecture.md',
  'device-porting-plan.md',
  'matter-plan.md',
  'touchlink-plan.md',
  'migration.md',
  'notes/**',
  // hand-written notes of a device, shown on its page
  'devices/notes/**',
]

/** True when `file` (relative to docs/) is a page of the site. */
function isPage(file: string): boolean {
  if (!file.endsWith('.md')) return false
  return !internal.some((p) =>
    p.endsWith('/**') ? file.startsWith(p.slice(0, -2)) : file === p,
  )
}

/**
 * Relative links to what is not a page of the site (code, the skills, internal notes, data
 * files) go to GitHub, so the Markdown keeps links that work when it is read in the repository.
 */
function githubLink(href: string, page: string): string | undefined {
  if (/^([a-z]+:|#|\/)/i.test(href)) return undefined
  const [target, hash] = href.split('#')
  if (!target) return undefined
  const resolved = path.posix.normalize(path.posix.join(path.posix.dirname(page), target))
  const outside = resolved.startsWith('../')
  if (!outside && isPage(resolved)) return undefined
  const inRepo = outside ? resolved.slice(3) : `docs/${resolved}`
  return repoLink(inRepo, hash)
}

export default defineConfig({
  title,
  description,
  lang: 'en-US',
  base: '/zigbee2mqtt-rs/',
  // VitePress doesn't prefix `head` links with `base`
  head: [
    ['link', { rel: 'icon', href: '/zigbee2mqtt-rs/favicon.ico', sizes: '16x16 32x32 48x48' }],
    ['link', { rel: 'icon', type: 'image/png', href: '/zigbee2mqtt-rs/icon-192.png', sizes: '192x192' }],
    ['link', { rel: 'apple-touch-icon', href: '/zigbee2mqtt-rs/apple-touch-icon.png' }],
    ['meta', { name: 'theme-color', content: '#1b1b1f' }],
    [
      'meta',
      {
        name: 'keywords',
        content:
          'zigbee2mqtt, zigbee, mqtt, rust, home assistant, zigbee coordinator, ember, ezsp, z-stack, home automation, raspberry pi',
      },
    ],
    ['meta', { property: 'og:type', content: 'website' }],
    ['meta', { property: 'og:site_name', content: title }],
    ['meta', { property: 'og:locale', content: 'en_US' }],
    ['meta', { property: 'og:image', content: socialImage }],
    ['meta', { property: 'og:image:type', content: 'image/png' }],
    ['meta', { property: 'og:image:width', content: '1200' }],
    ['meta', { property: 'og:image:height', content: '630' }],
    ['meta', { property: 'og:image:alt', content: 'zigbee2mqtt-rs: zigbee2mqtt in Rust, with its logo, a crab dressed as a bee' }],
    ['meta', { name: 'twitter:card', content: 'summary_large_image' }],
    ['meta', { name: 'twitter:image', content: socialImage }],
  ],
  sitemap: { hostname: site },
  // a device page's title and description, from its entry in devices.json; the device counts
  // (`{coverage.definitions}`) of a page's description and features, from coverage.json
  transformPageData(pageData) {
    const { deviceTitle, deviceDescription } = pageData.params ?? {}
    if (deviceTitle) {
      pageData.title = deviceTitle
      pageData.description = deviceDescription
      return
    }
    const fill = (text: unknown) => (typeof text === 'string' ? fillCoverage(text, coverage()) : text)
    pageData.description = fill(pageData.description) as string
    pageData.frontmatter.description = fill(pageData.frontmatter.description)
    for (const feature of pageData.frontmatter.features ?? []) {
      feature.title = fill(feature.title)
      feature.details = fill(feature.details)
    }
  },
  // per page: canonical URL and what a shared link shows
  transformHead({ pageData }) {
    const url = pageUrl(pageData.relativePath)
    const pageTitle = pageData.frontmatter.layout === 'home' ? pageData.title : `${pageData.title} | ${title}`
    const pageDescription = pageData.description || description
    return [
      ['link', { rel: 'canonical', href: url }],
      ['meta', { property: 'og:url', content: url }],
      ['meta', { property: 'og:title', content: pageTitle }],
      ['meta', { property: 'og:description', content: pageDescription }],
      ['meta', { name: 'twitter:title', content: pageTitle }],
      ['meta', { name: 'twitter:description', content: pageDescription }],
    ]
  },
  cleanUrls: true,
  // the hash map of every page (4000+ device pages) in one cached file, not inlined in each page
  metaChunk: true,
  srcExclude: internal,
  // the device list is one large page
  vite: { build: { chunkSizeWarningLimit: 2000 } },

  markdown: {
    // Shiki has no Rhai grammar; Rust's is close enough
    languageAlias: { rhai: 'rust' },
    config(md) {
      const render = md.renderer.rules.link_open
      md.renderer.rules.link_open = (tokens, idx, options, env, self) => {
        const token = tokens[idx]
        const href = token.attrGet('href')
        const github = href ? githubLink(href, env.relativePath) : undefined
        if (github) {
          token.attrSet('href', github)
          token.attrSet('target', '_blank')
          token.attrSet('rel', 'noreferrer')
        }
        return render ? render(tokens, idx, options, env, self) : self.renderToken(tokens, idx, options)
      }
    },
  },

  themeConfig: {
    nav: [
      { text: 'Guide', link: '/guide/getting-started' },
      { text: 'Devices', link: '/devices/' },
      { text: 'Reference', link: '/reference/compatibility' },
      { text: versionLabel, link: versionLink },
    ],
    sidebar: [
      {
        text: 'Guide',
        items: [
          { text: 'Getting started', link: '/guide/getting-started' },
          { text: 'Docker', link: '/guide/docker' },
          { text: 'Memory and small devices', link: '/guide/memory' },
          { text: 'Coordinators', link: '/guide/coordinators' },
          { text: 'Configuration', link: '/guide/configuration' },
          { text: 'OTA updates', link: '/guide/ota' },
          { text: 'Home Assistant', link: '/guide/home-assistant' },
        ],
      },
      {
        text: 'Devices',
        items: [
          { text: 'Supported devices', link: '/devices/' },
          { text: 'Support new devices', link: '/device-support/support-new-devices' },
          { text: 'Device script API', link: '/device-support/script-api' },
        ],
      },
      {
        text: 'Reference',
        items: [
          { text: 'Compatibility', link: '/reference/compatibility' },
          { text: 'Settings', link: '/reference/settings' },
          { text: 'MQTT / WebSocket API', link: '/reference/api' },
        ],
      },
      {
        text: 'Development',
        items: [{ text: 'Code layout', link: '/development/code-layout' }],
      },
    ],
    socialLinks: [{ icon: 'github', link: repo }],
    // edits go to main, whichever release the site shows
    editLink: {
      pattern: `${repo}/edit/main/docs/:path`,
      text: 'Edit this page on GitHub',
    },
    search: { provider: 'local' },
    outline: [2, 3],
  },
})
