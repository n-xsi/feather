<script setup lang="ts">
const song = useSong()
const picked = ref(song.value)
const playing = computed(() => songs.find((s) => s.id === picked.value)!)

// the second song comes on by itself, unless someone picks one first
let next: ReturnType<typeof setTimeout> | undefined
const moved = useState('moved', () => false)

function shown(s: Song) {
  song.value = s
  if (moved.value || matchMedia('(prefers-reduced-motion: reduce)').matches) return
  clearTimeout(next)
  next = setTimeout(() => (picked.value = 'green'), 2200)
}

function stay() {
  moved.value = true
  clearTimeout(next)
}
watch(picked, stay)
onUnmounted(stay)

// a cover can be clicked before this script has loaded
const early = import.meta.client && document.querySelector<HTMLInputElement>('[name=song]:checked')?.value
onMounted(() => early && (picked.value = early as Song))
</script>

<template>
  <div class="wrap hero">
    <SongShot
      class="window"
      :song="picked"
      name="home"
      :alt="`Feather’s home page while ${playing.title} by ${playing.artist} plays`"
      :width="2160"
      :height="1090"
      :widths="[1160, 2160]"
      sizes="(min-width: 1260px) 1160px, 92vw"
      :phone="[860, 1000]"
      first
      @shown="shown"
    />
    <div class="under">
      <div>
        <h2>A light Spotify client for Windows, Mac and Linux</h2>
        <p>Its colours come from the cover. Try one:</p>
      </div>
      <fieldset @pointerover="stay" @focusin="stay">
        <legend class="sr">Song playing in the pictures</legend>
        <label v-for="s in songs" :key="s.id" :title="`${s.title}, ${s.artist}`">
          <input v-model="picked" type="radio" name="song" :value="s.id" />
          <img :src="`/shots/cover-${s.id}.webp`" width="144" height="144" :alt="`${s.title} by ${s.artist}`" />
        </label>
      </fieldset>
    </div>
  </div>
</template>

<style scoped>
.hero {
  container-type: inline-size;
}

.under {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1.5rem 2rem;
  margin-top: 1.9rem;
}

/* fits in one line next to the covers */
h2 {
  font-size: min(2rem, 2.7cqi);
}

p {
  margin-top: 0.35rem;
  color: var(--dim);
  font-size: 1.0625rem;
}

fieldset {
  display: flex;
  flex: none;
  gap: 0.75rem;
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
  inset: 0;
  margin: 0;
  opacity: 0;
  cursor: pointer;
}

label img {
  width: 3.75rem;
  height: 3.75rem;
  border-radius: 9px;
  outline: 2px solid transparent;
  outline-offset: 3px;
  transition:
    outline-color 0.2s var(--ease),
    scale 0.2s var(--ease);
}

label:hover img {
  outline-color: var(--line);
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

@media (max-width: 980px) {
  .under {
    flex-direction: column;
    align-items: flex-start;
  }
  h2 {
    font-size: 2rem;
  }
}

@media (max-width: 640px) {
  h2 {
    font-size: 1.75rem;
  }
}

@media (max-width: 400px) {
  fieldset {
    gap: 0.65rem;
  }
  label img {
    width: 3.4rem;
    height: 3.4rem;
  }
}
</style>
