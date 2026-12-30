<script setup lang="ts">
// The app's home page, and covers to play: each gives the window, and this page, its colours.
const songs: { tint: Tint; title: string; artist: string }[] = [
  { tint: 'red', title: 'Paper Lanterns', artist: 'Kite Season' },
  { tint: 'gold', title: 'Silent Engines', artist: 'Nova Lane' },
  { tint: 'green', title: 'Weightless', artist: 'Iris Vale' },
  { tint: 'blue', title: 'Velvet Static', artist: 'Static Gardens' },
  { tint: 'grey', title: 'Afterglow Avenue', artist: 'Marlow Bay' },
]

const root = ref<HTMLElement | null>(null)
const picked = ref<Tint>('red')
// The picture follows once it has loaded. The others start loading when someone reaches for the covers.
const shown = ref<Tint>('red')
const all = ref(false)
useTint(root, () => shown.value)

watch(picked, async (tint) => {
  all.value = true
  await nextTick()
  await root.value?.querySelector<HTMLImageElement>(`[data-tint=${tint}]`)?.decode().catch(() => {})
  if (picked.value === tint) shown.value = tint
})
</script>

<template>
  <section ref="root" class="wrap">
    <div class="pan">
      <div class="shots">
        <template v-for="s in songs" :key="s.tint">
          <AppShot
            v-if="all || s.tint === 'red'"
            :name="`home-${s.tint}`"
            :data-tint="s.tint"
            :class="{ on: shown === s.tint }"
            :first="s.tint === 'red'"
            :alt="`Resona’s home page while ${s.title} plays: the library on the left, songs on repeat and recent albums in the middle, what plays next on the right and the player along the bottom.`"
          />
        </template>
      </div>
    </div>

    <div class="under">
      <div>
        <h2>A small, native Spotify client for Windows and Linux</h2>
        <p class="lede">Its window takes its colours from the cover that’s playing. Pick another one to see.</p>
      </div>
      <fieldset @pointerenter="all = true" @focusin="all = true">
        <legend class="sr">The song playing in the picture</legend>
        <label v-for="s in songs" :key="s.tint" :title="`${s.title}, ${s.artist}`">
          <input v-model="picked" type="radio" name="cover" :value="s.tint" />
          <img :src="`/shots/cover-${s.tint}.webp`" width="144" height="144" :alt="`${s.title} by ${s.artist}`" />
        </label>
      </fieldset>
    </div>
  </section>
</template>

<style scoped>
.shots {
  display: grid;
  aspect-ratio: 1440 / 900;
  border-radius: var(--r-panel);
  background: var(--frame);
  overflow: hidden;
}

/* The next picture fades in over the last one, as long as the page's colours take. */
.shots img {
  grid-area: 1 / 1;
  width: 100%;
  opacity: 0;
  visibility: hidden;
  transition:
    opacity 0s 0.8s,
    visibility 0s 0.8s;
}

.shots img.on {
  z-index: 1;
  opacity: 1;
  visibility: visible;
  transition: opacity var(--fade);
}

.under {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 2rem 4rem;
  margin-top: 2.25rem;
}

.under .lede {
  max-width: 72ch;
}

fieldset {
  display: flex;
  flex: none;
  gap: 0.85rem;
  margin: 0;
  padding: 0;
  border: 0;
}

label {
  position: relative;
  cursor: pointer;
}

input {
  position: absolute;
  opacity: 0;
  inset: 0;
  margin: 0;
  cursor: pointer;
}

label img {
  width: 4.5rem;
  height: 4.5rem;
  border-radius: 8px;
  outline: 2px solid transparent;
  outline-offset: 3px;
  transition:
    outline-color 0.2s var(--ease),
    scale 0.2s var(--ease);
}

label:hover img {
  outline-color: var(--other);
}

label:active img {
  scale: 0.97;
}

input:checked + img {
  outline-color: var(--text);
}

input:focus-visible + img {
  outline-width: 4px;
}

@media (max-width: 1180px) {
  .under {
    flex-direction: column;
    align-items: flex-start;
  }
}

/* On a phone the window is wider than the screen, to be readable: it slides sideways. */
@media (max-width: 640px) {
  .pan {
    margin-inline: calc(-1 * var(--gutter));
    padding-inline: var(--gutter);
    overflow-x: auto;
    scrollbar-width: none;
  }
  .shots {
    width: 760px;
  }
  .under {
    margin-top: 1.5rem;
  }
  fieldset {
    gap: 0.7rem;
  }
  label img {
    width: 3.5rem;
    height: 3.5rem;
  }
}
</style>
