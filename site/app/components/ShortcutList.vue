<script setup lang="ts">
// The defaults in src/ui/keybinds/action.rs
const shortcuts: [action: string, ...keys: string[]][] = [
  ['Play or pause', 'Space'],
  ['Next, previous', 'Ctrl →', 'Ctrl ←'],
  ['Skip 10 seconds', 'Shift →', 'Shift ←'],
  ['Shuffle', 'Ctrl S'],
  ['Repeat', 'Ctrl R'],
  ['Like the song', 'Ctrl L'],
  ['Volume', 'Ctrl ↑', 'Ctrl ↓'],
  ['Mute', 'M'],
  ['Search', 'Ctrl K'],
  ['Back, forward', 'Alt ←', 'Alt →'],
  ['Full-screen player', 'Ctrl F'],
  ['Full screen', 'F11'],
  ['Lyrics', 'Ctrl Y'],
  ['Up next', 'Ctrl J'],
  ['Queue', 'Ctrl Shift J'],
  ['Recently played', 'Ctrl H'],
  ['Fold the sidebar', 'Ctrl B'],
  ['Settings', 'Ctrl ,'],
]

const onMac: Record<string, string[]> = {
  'Back, forward': ['⌘ [', '⌘ ]'],
  'Full screen': ['⇧ ⌘ F'],
  Queue: ['⇧ ⌘ J'],
  'Recently played': ['⇧ ⌘ H'],
}

const system = useSystem()
const list = computed(() =>
  shortcuts.map(([action, ...keys]) => ({
    action,
    keys:
      system.value === 'mac'
        ? (onMac[action] ?? keys.map((k) => k.replace('Ctrl', '⌘').replace('Shift', '⇧')))
        : keys,
  })),
)
</script>

<template>
  <dl>
    <div v-for="s in list" :key="s.action">
      <dt>{{ s.action }}</dt>
      <dd>
        <kbd v-for="k in s.keys" :key="k">{{ k }}</kbd>
      </dd>
    </div>
  </dl>
</template>

<style scoped>
dl {
  columns: 2;
  column-gap: 4rem;
  max-width: 44rem;
}

dl > div {
  display: flex;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.2rem 0;
  break-inside: avoid;
}

dd {
  display: flex;
  gap: 0.4rem;
}

kbd {
  padding: 0.05rem 0.5rem;
  border-radius: var(--r-key);
  background: var(--raised);
  font: 500 0.875rem / 1.6 var(--font);
  white-space: nowrap;
}

@media (max-width: 720px) {
  dl {
    columns: 1;
    max-width: 24rem;
  }
}
</style>
