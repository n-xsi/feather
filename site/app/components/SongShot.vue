<script setup lang="ts">
/** A screenshot that exists once per song. Fades when the song changes. */
const props = defineProps<{
  song: Song
  name: string
  alt: string
  width: number
  height: number
  /** if it comes in more than one size */
  widths?: number[]
  sizes?: string
  /** size of the one for narrow screens */
  phone?: [number, number]
  first?: boolean
}>()
const emit = defineEmits<{ shown: [song: Song] }>()

let last = 0
const layers = ref([{ id: last, song: props.song, on: true }])
const root = ref<HTMLElement | null>(null)
const current = () => root.value?.querySelector<HTMLImageElement>('.on')

watch(
  () => props.song,
  (song) => {
    // nothing to fade from if the last one never loaded
    const seen = current()?.naturalWidth ? layers.value.filter((l) => l.on) : []
    layers.value = [...seen, { id: ++last, song, on: !seen.length }]
  },
)

async function loaded(event: Event, id: number) {
  await (event.target as HTMLImageElement).decode().catch(() => {})
  const layer = layers.value.find((l) => l.id === id)
  if (!layer) return
  layer.on = true
  emit('shown', layer.song)
  // the old ones are covered by now
  setTimeout(() => (layers.value = layers.value.filter((l) => l.id >= id)), 1000)
}

// the first one can be done before this runs
onMounted(() => current()?.complete && emit('shown', props.song))

const file = (song: Song, width?: number) => `/shots/${props.name}-${song}${width ? `-${width}` : ''}.webp`
const srcset = (song: Song) => props.widths?.map((w) => `${file(song, w)} ${w}w`).join(', ')
</script>

<template>
  <div ref="root" class="shot">
    <picture v-for="l in layers" :key="l.id">
      <source
        v-if="phone"
        media="(max-width: 640px)"
        :srcset="`/shots/${name}-phone-${l.song}.webp`"
        :width="phone[0]"
        :height="phone[1]"
      />
      <img
        :src="file(l.song, widths?.[0])"
        :srcset="srcset(l.song)"
        :sizes="sizes"
        :width="width"
        :height="height"
        :alt="alt"
        :class="{ on: l.on }"
        :loading="first ? undefined : 'lazy'"
        :fetchpriority="first ? 'high' : undefined"
        decoding="async"
        @load="loaded($event, l.id)"
      />
    </picture>
  </div>
</template>

<style scoped>
.shot {
  display: grid;
}

picture {
  grid-area: 1 / 1;
}

img {
  width: 100%;
  opacity: 0;
  transition: opacity var(--slow);
}

.on {
  opacity: 1;
}
</style>
