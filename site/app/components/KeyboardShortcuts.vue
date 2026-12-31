<script setup lang="ts">
// The app's defaults, grouped as in its settings (src/ui/keybinds/action.rs).
const shortcuts: { group: string; keys: [combos: string[][], action: string][] }[] = [
  {
    group: 'Playback',
    keys: [
      [[['Space']], 'Play or pause'],
      [[['Ctrl', '→'], ['Ctrl', '←']], 'Next or previous song'],
      [[['Shift', '→'], ['Shift', '←']], 'Forward or back 10 seconds'],
      [[['Ctrl', 'S']], 'Shuffle'],
      [[['Ctrl', 'R']], 'Repeat'],
      [[['Ctrl', 'L']], 'Like the song'],
    ],
  },
  {
    group: 'Volume',
    keys: [
      [[['Ctrl', '↑'], ['Ctrl', '↓']], 'Louder or quieter'],
      [[['M']], 'Mute'],
    ],
  },
  {
    group: 'Navigation',
    keys: [
      [[['Ctrl', 'K']], 'Search'],
      [[['Alt', '←'], ['Alt', '→']], 'Back or forward'],
      [[['Ctrl', 'F']], 'Full-screen player'],
      [[['F11']], 'Full screen'],
      [[['Ctrl', 'Y']], 'Lyrics'],
      [[['Ctrl', 'J']], 'Show or hide Up next'],
      [[['Ctrl', 'Shift', 'J']], 'Queue'],
      [[['Ctrl', 'H']], 'Recently played'],
      [[['Ctrl', 'B']], 'Fold the sidebar'],
      [[['Ctrl', ',']], 'Settings'],
    ],
  },
]

// What differs on a Mac, besides the names of the keys.
const onMac: Record<string, string[][]> = {
  'Back or forward': [['⌘', '['], ['⌘', ']']],
  'Full screen': [['⇧', '⌘', 'F']],
  Queue: [['⇧', '⌘', 'J']],
  'Recently played': [['⇧', '⌘', 'H']],
}

const system = useSystem()
const macKeys: Record<string, string> = { Ctrl: '⌘', Shift: '⇧' }
const combosFor = (combos: string[][], action: string) =>
  system.value === 'mac' ? (onMac[action] ?? combos.map((c) => c.map((k) => macKeys[k] ?? k))) : combos
</script>

<template>
  <section id="shortcuts" class="wrap section">
    <h2>Keyboard shortcuts</h2>
    <p class="lede">These are the defaults. You can change every one of them in Settings.</p>
    <div class="keys">
      <div v-for="s in shortcuts" :key="s.group" :class="s.group.toLowerCase()">
        <h3>{{ s.group }}</h3>
        <ul>
          <li v-for="[combos, action] in s.keys" :key="action">
            <span class="combos">
              <span v-for="(combo, i) in combosFor(combos, action)" :key="i">
                <kbd v-for="k in combo" :key="k">{{ k }}</kbd>
              </span>
            </span>
            {{ action }}
          </li>
        </ul>
      </div>
    </div>
  </section>
</template>

<style scoped>
/* Playback and Volume on the left, Navigation on the right. */
.keys {
  display: grid;
  grid-template: 'playback navigation' auto 'volume navigation' 1fr / minmax(0, 1fr) minmax(0, 1fr);
  gap: 1.75rem var(--column-gap);
  margin-top: 1.75rem;
}

.playback {
  grid-area: playback;
}

.volume {
  grid-area: volume;
}

.navigation {
  grid-area: navigation;
}

.keys ul {
  display: grid;
  gap: 0.5rem;
  margin-top: 0.75rem;
}

.keys li {
  display: grid;
  grid-template-columns: 12.5rem minmax(0, 1fr);
  align-items: center;
  color: var(--dim);
}

.combos {
  display: flex;
  gap: 0.9rem;
}

.combos > span {
  display: flex;
  gap: 0.25rem;
}

kbd {
  display: grid;
  place-items: center;
  min-width: 1.65rem;
  height: 1.65rem;
  padding: 0 0.45rem;
  border-radius: var(--r-key);
  background: var(--raised);
  color: var(--text);
  font: 600 0.8125rem var(--font);
}

@media (max-width: 760px) {
  .keys {
    grid-template: 'playback' 'volume' 'navigation' / minmax(0, 1fr);
  }
  .keys li {
    grid-template-columns: 11.5rem minmax(0, 1fr);
  }
}
</style>
