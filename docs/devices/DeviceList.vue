<script setup lang="ts">
// The supported devices with a search over vendor, model, description and white labels.
import { computed, ref } from 'vue'
import { withBase } from 'vitepress'
import { data as devices } from './devices.data'

/** Rows shown before "Show all" (rendering thousands of rows at once is slow). */
const PAGE = 200

const query = ref('')
const partial = ref(false)
/** `''` (any), an origin of the list (`zigbee2mqtt`, `ZHA`, `other`), or `own` (not in zigbee2mqtt) */
const origin = ref('')
const showAll = ref(false)

const ORDER = ['zigbee2mqtt', 'ZHA', 'other']
const origins = ORDER.filter((o) => devices.some((d) => d.origin.includes(o)))
const hasOwn = devices.some((d) => d.own)

const words = computed(() => query.value.toLowerCase().split(/\s+/).filter(Boolean))

const matching = computed(() =>
  devices.filter((d) => {
    if (partial.value && d.state === '✅') return false
    if (origin.value === 'own' ? !d.own : origin.value && !d.origin.includes(origin.value)) return false
    const haystack = [d.vendor, d.model, d.description, ...d.also].join(' ').toLowerCase()
    return words.value.every((w) => haystack.includes(w))
  }),
)

const shown = computed(() => (showAll.value ? matching.value : matching.value.slice(0, PAGE)))
</script>

<template>
  <div class="device-list">
    <div class="filters">
      <input
        v-model="query"
        type="search"
        placeholder="Search by vendor, model or description (e.g. sonoff snzb-02, TS0601 thermostat)"
        aria-label="Search devices"
      />
      <label><input v-model="partial" type="checkbox" /> only partly ported (🟡)</label>
      <label>
        origin
        <select v-model="origin" aria-label="Filter by origin">
          <option value="">any</option>
          <option v-for="o in origins" :key="o" :value="o">{{ o }}</option>
          <option v-if="hasOwn" value="own">not in zigbee2mqtt</option>
        </select>
      </label>
    </div>
    <p class="count">
      {{ matching.length }} of {{ devices.length }} devices<template v-if="!devices.length">
        (devices.json was not generated)</template
      >
    </p>
    <table>
      <thead>
        <tr>
          <th>Device</th>
          <th>Origin</th>
          <th>State</th>
          <th>Verified</th>
          <th>Ported</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="d in shown" :key="d.slug">
          <td>
            {{ d.vendor }} <a :href="withBase(`/devices/${d.slug}`)">{{ d.model }}</a> — {{ d.description }}
            <div v-if="d.own" class="also">Not in zigbee2mqtt</div>
            <div v-if="d.also.length" class="also">Also: {{ d.also.join(', ') }}</div>
          </td>
          <td class="origin">{{ d.origin.join(' + ') }}</td>
          <td class="state">{{ d.state }}</td>
          <td>{{ d.verified }}</td>
          <td class="date">{{ d.date }}</td>
        </tr>
      </tbody>
    </table>
    <button v-if="!showAll && matching.length > PAGE" class="more" @click="showAll = true">
      Show all {{ matching.length }}
    </button>
  </div>
</template>

<style scoped>
.filters {
  display: flex;
  flex-wrap: wrap;
  gap: 12px;
  align-items: center;
  margin-top: 16px;
}
.filters input[type='search'] {
  flex: 1 1 320px;
  padding: 8px 12px;
  border: 1px solid var(--vp-c-divider);
  border-radius: 8px;
  background: var(--vp-c-bg-soft);
}
.count {
  color: var(--vp-c-text-2);
}
.also {
  font-size: 0.85em;
  color: var(--vp-c-text-2);
}
.state {
  text-align: center;
}
.origin {
  white-space: nowrap;
}
.filters select {
  margin-left: 4px;
  padding: 4px 8px;
  border: 1px solid var(--vp-c-divider);
  border-radius: 8px;
  background: var(--vp-c-bg-soft);
}
.date {
  white-space: nowrap;
}
.more {
  margin-top: 12px;
  padding: 6px 14px;
  border: 1px solid var(--vp-c-divider);
  border-radius: 8px;
}
</style>
