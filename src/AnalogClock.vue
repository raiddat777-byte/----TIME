<script setup>
import { computed } from 'vue'

const props = defineProps({ parts: { type: Array, required: true } })
const hands = computed(() => {
  const [hours, minutes, seconds] = props.parts
  return [(hours % 12) * 30 + minutes / 2 + seconds / 120, minutes * 6 + seconds / 10, seconds * 6]
})
</script>

<template>
  <svg class="clock" viewBox="0 0 128 128" aria-hidden="true">
    <defs>
      <linearGradient id="rim" x2="0.8" y2="1">
        <stop stop-color="#f8f8fb" />
        <stop offset=".44" stop-color="#a1a7ad" />
        <stop offset=".75" stop-color="#f2f2f5" />
        <stop offset="1" stop-color="#9ca0a8" />
      </linearGradient>
      <radialGradient id="dial" cx=".62" cy=".7" r=".72">
        <stop stop-color="#fbfdfd" />
        <stop offset=".85" stop-color="#e2ecef" />
        <stop offset="1" stop-color="#c5cfd4" />
      </radialGradient>
      <linearGradient id="reflection" x1=".2" y1="0" x2=".76" y2="1">
        <stop stop-color="#fff" stop-opacity=".08" />
        <stop offset="1" stop-color="#fff" stop-opacity=".52" />
      </linearGradient>
    </defs>
    <circle cx="64" cy="64" r="62" fill="url(#rim)" stroke="#858991" />
    <circle cx="64" cy="64" r="60.6" fill="none" stroke="#e6e9ed" stroke-opacity=".85" />
    <circle cx="64" cy="64" r="58.6" fill="#c6cbd0" stroke="#757d85" />
    <circle cx="64" cy="64" r="56.4" fill="url(#dial)" stroke="#b0b9bf" />
    <path d="M13 85Q42 45 116 46A55 55 0 1 0 13 85Z" fill="url(#reflection)" />
    <line v-for="tick in 60" :key="tick" x1="64" x2="64" y1="13"
      :y2="tick % 5 === 0 ? 21 : 15"
      :stroke="tick % 5 === 0 ? '#244f60' : '#507a89'"
      :stroke-opacity="tick > 45 || tick < 14 || tick % 5 !== 0 ? .57 : 1"
      :stroke-width="tick % 5 === 0 ? 1.15 : .85"
      :transform="`rotate(${tick * 6} 64 64)`" />
    <path d="M62.2 65.5 63.1 30 64 27 64.9 30 65.8 65.5Z" fill="#485e66"
      :transform="`rotate(${hands[0]} 64 64)`" />
    <path d="M62.9 66 63.3 18 64 15 64.7 18 65.1 66Z" fill="#53676f"
      :transform="`rotate(${hands[1]} 64 64)`" />
    <path d="M64 49V113" stroke="#296171" stroke-width=".75" opacity=".58"
      :transform="`rotate(${hands[2] + 180} 64 64)`" />
    <circle cx="64" cy="64" r="3.15" fill="#254c59" />
    <circle cx="63.4" cy="63.3" r="1.25" fill="#69858e" opacity=".6" />
  </svg>
</template>
