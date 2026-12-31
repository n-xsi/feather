<script setup lang="ts">
// Tabs like the app's: a line slides under the open one.
const props = defineProps<{ tabs: { id: string; label: string }[]; label: string; controls: string }>()
const open = defineModel<number>({ required: true })

const bar = ref<HTMLElement | null>(null)
const tab = (i: number) => bar.value!.children[i] as HTMLElement

// The line, once the open tab has been measured. Until then the tab draws its own.
const line = ref<{ x: number; w: number }>()
function underline(i: number) {
  line.value = { x: tab(i).offsetLeft, w: tab(i).offsetWidth }
}
let resized: ResizeObserver | undefined
onMounted(() => {
  resized = new ResizeObserver(() => underline(open.value))
  resized.observe(tab(0))
})
onUnmounted(() => resized?.disconnect())

function show(i: number) {
  open.value = i
  underline(i)
  // On a phone the tabs scroll sideways: bring this one to the middle.
  const { offsetLeft, offsetWidth } = tab(i)
  bar.value!.scrollTo({ left: offsetLeft - (bar.value!.clientWidth - offsetWidth) / 2, behavior: 'smooth' })
}

// Arrow keys, Home and End move between the tabs.
function key(e: KeyboardEvent) {
  const last = props.tabs.length - 1
  const to = { ArrowRight: open.value + 1, ArrowLeft: open.value - 1, Home: 0, End: last }[e.key]
  if (to === undefined) return
  e.preventDefault()
  const i = to < 0 ? last : to > last ? 0 : to
  show(i)
  tab(i).focus()
}
</script>

<template>
  <div ref="bar" class="tabs" role="tablist" :aria-label="label" @keydown="key">
    <button
      v-for="(t, i) in tabs"
      :id="`tab-${t.id}`"
      :key="t.id"
      type="button"
      role="tab"
      :class="{ own: !line }"
      :aria-selected="open === i"
      :aria-controls="controls"
      :tabindex="open === i ? 0 : -1"
      @click="show(i)"
    >
      {{ t.label }}
    </button>
    <span v-if="line" class="line" :style="{ translate: `${line.x}px`, width: `${line.w}px` }" />
  </div>
</template>

<style scoped>
.tabs {
  position: relative;
  display: flex;
  gap: 1.6rem;
}

button {
  position: relative;
  flex: none;
  padding: 0 0 0.5rem;
  border: 0;
  background: none;
  color: var(--faint);
  font: 650 1.2rem / 1.3 var(--font);
  letter-spacing: -0.012em;
  cursor: pointer;
  transition: color 0.25s var(--ease);
}

button:hover,
button[aria-selected='true'] {
  color: var(--text);
}

button.own[aria-selected='true']::after,
.line {
  content: '';
  position: absolute;
  bottom: 0;
  left: 0;
  width: 100%;
  height: 2px;
  border-radius: 2px;
  background: var(--text);
}

.line {
  transition:
    translate 0.35s var(--ease),
    width 0.35s var(--ease);
}

@media (max-width: 980px) {
  .tabs {
    margin-inline: calc(-1 * var(--gutter));
    padding-inline: var(--gutter);
    overflow-x: auto;
    scrollbar-width: none;
  }
}
</style>
