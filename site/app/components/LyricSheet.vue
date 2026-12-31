<script setup lang="ts">
// Lyrics that follow a song, as in the app's full-screen player. Whoever shows them calls step() for each frame.
const props = defineProps<{ lines: Word[][] }>()
const emit = defineEmits<{
  /** Someone chose a line to go on from. */
  play: []
  /** Something is about to move. */
  wake: []
}>()

const list = ref<HTMLElement | null>(null)
const { now, pointed, place, step, jump } = useLyricSheet(list, props.lines)
defineExpose({ step })
watch(pointed, () => emit('wake'))

function go(line: number) {
  if (!props.lines[line]) return
  jump(line)
  emit('play')
}

/** Up and down go from line to line, so the list is one stop for the Tab key. */
function move(by: number) {
  const line = now.value + by
  go(line)
  list.value!.children[line]?.querySelector('button')!.focus({ preventScroll: true })
}

function onFocus(e: FocusEvent, line: number) {
  if ((e.target as HTMLElement).matches(':focus-visible')) pointed.value = line
}

let sized: ResizeObserver | undefined
onMounted(() => {
  place()
  sized = new ResizeObserver(place)
  sized.observe(list.value!)
  sized.observe(list.value!.parentElement!)
})
onUnmounted(() => sized?.disconnect())
</script>

<template>
  <div class="sheet">
    <ol ref="list" @keydown.up.prevent="move(-1)" @keydown.down.prevent="move(1)">
      <li v-for="(line, i) in lines" :key="i">
        <button
          type="button"
          :tabindex="i === now ? 0 : -1"
          :aria-current="i === now"
          @click="go(i)"
          @focus="onFocus($event, i)"
          @blur="pointed = -1"
          @pointerenter="pointed = i"
          @pointerleave="pointed = -1"
        >
          <template v-for="(w, k) in line" :key="k"
            ><span class="word">{{ w.text }}</span
            >{{ ' ' }}</template
          >
        </button>
      </li>
    </ol>
  </div>
</template>

<style scoped>
/* The lines fade out towards the top and the bottom. Their blur has room at the sides. */
.sheet {
  height: 100%;
  margin: 0 -1rem;
  padding: 0 1rem;
  overflow: clip;
  mask-image: linear-gradient(transparent 4%, #000 20%, #000 76%, transparent 96%);
  animation: appear 0.6s var(--ease);
}

@keyframes appear {
  from {
    opacity: 0;
  }
}

ol {
  font-size: clamp(1.45rem, 2.2vw, 1.75rem);
}

li {
  width: fit-content;
  margin-bottom: 0.57em;
  font-size: 1.08em;
  transform-origin: 0 0;
  will-change: transform, opacity, filter;
}

button {
  display: block;
  padding: 0;
  border: 0;
  background: none;
  color: inherit;
  font: inherit;
  font-weight: 800;
  line-height: 1.2;
  letter-spacing: -0.018em;
  text-align: start;
  text-wrap: balance;
  cursor: pointer;
}

/* The light comes in from the left. --light is how far its edge is into the word, --unsung how bright a letter
   is that it hasn't reached yet, and --up how far the word has risen. */
.word {
  --light: -2em;
  display: inline-block;
  /* Letters can reach out of their boxes. */
  margin: -0.1em -0.06em -0.15em;
  padding: 0.1em 0.06em 0.15em;
  background: linear-gradient(
    90deg,
    #fff calc(var(--light) - 0.75em),
    rgb(255 255 255 / calc(0.844 + 0.156 * var(--unsung, 1))) calc(var(--light) - 0.375em),
    rgb(255 255 255 / calc(0.5 + 0.5 * var(--unsung, 1))) var(--light),
    rgb(255 255 255 / calc(0.156 + 0.844 * var(--unsung, 1))) calc(var(--light) + 0.375em),
    rgb(255 255 255 / var(--unsung, 1)) calc(var(--light) + 0.75em)
  );
  background-clip: text;
  color: transparent;
  translate: 0 calc(var(--up, 0) * -2px);
}

button[aria-current='true'] .word {
  will-change: translate;
}

@media (forced-colors: active) {
  .word {
    background: none;
    color: CanvasText;
  }
}
</style>
