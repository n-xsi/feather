<script setup lang="ts">
// The app's home page, and covers to play: each gives the window, and this page, its colours.
const songs: { tint: Tint; title: string; artist: string }[] = [
  { tint: 'grey', title: 'kiss me', artist: 'Ariana Grande' },
  { tint: 'red', title: 'Illegal', artist: 'PinkPantheress' },
  { tint: 'gold', title: 'Chicago', artist: 'Michael Jackson' },
  { tint: 'green', title: 'Happiness', artist: 'Rex Orange County' },
  { tint: 'blue', title: 'BIRDS OF A FEATHER', artist: 'Billie Eilish' },
]

const root = ref<HTMLElement | null>(null)
const picked = ref<Tint>('grey')
// The picture follows once it has loaded. The others start loading when someone reaches for the covers.
const shown = ref<Tint>('grey')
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
    <ShotStack class="window">
      <template v-for="s in songs" :key="s.tint">
        <AppShot
          v-if="all || s.tint === 'grey'"
          :name="`home-${s.tint}`"
          :data-tint="s.tint"
          :class="{ on: shown === s.tint }"
          :first="s.tint === 'grey'"
          :alt="`Feather’s home page while ${s.title} plays: the library on the left, songs on repeat and Spotify’s mixes in the middle, what plays next on the right and the player along the bottom.`"
        />
      </template>
    </ShotStack>

    <div class="under">
      <div>
        <h2>A small, native Spotify client for Windows, Mac and Linux</h2>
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
/* As long as the page's colours take to change. */
.window {
  --time: 0.8s;
  --curve: cubic-bezier(0.4, 0, 0.6, 1);
}

.under {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1.5rem 3rem;
  margin-top: 1.6rem;
}

.under .lede {
  max-width: 72ch;
}

fieldset {
  display: flex;
  flex: none;
  gap: 0.7rem;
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
  width: 3.4rem;
  height: 3.4rem;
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

@media (max-width: 860px) {
  .under {
    flex-direction: column;
    align-items: flex-start;
  }
}

@media (max-width: 640px) {
  label img {
    width: 3.5rem;
    height: 3.5rem;
  }
}
</style>
