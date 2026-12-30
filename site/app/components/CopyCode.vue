<script setup lang="ts">
const props = defineProps<{ text: string; what: string }>()

const code = ref<HTMLElement | null>(null)
const copied = ref(false)

async function copy() {
  try {
    await navigator.clipboard.writeText(props.text)
  } catch {
    // No access to the clipboard: select the text, ready for Ctrl+C.
    getSelection()?.selectAllChildren(code.value!)
    return
  }
  copied.value = true
  setTimeout(() => (copied.value = false), 1600)
}
</script>

<template>
  <div class="copy">
    <pre tabindex="0"><code ref="code">{{ text }}</code></pre>
    <button type="button" :aria-label="`Copy ${what}`" title="Copy" @click="copy">
      <AppIcon :name="copied ? 'check' : 'copy'" />
    </button>
    <span class="sr" role="status">{{ copied ? 'Copied' : '' }}</span>
  </div>
</template>

<style scoped>
.copy {
  position: relative;
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: start;
  border-radius: var(--r-ctrl);
  background: var(--frame);
}

/* Long commands scroll inside. */
pre {
  padding: 0.8rem 1rem;
  overflow-x: auto;
  scrollbar-width: thin;
  scrollbar-color: var(--lifted) transparent;
  line-height: 1.65;
}

pre:focus-visible {
  outline-offset: -2px;
  border-radius: var(--r-ctrl);
}

button {
  display: grid;
  place-items: center;
  width: 2.35rem;
  height: 2.35rem;
  margin: 0.4rem;
  padding: 0;
  border: 0;
  border-radius: var(--r-key);
  background: transparent;
  color: var(--dim);
  font-size: 1rem;
  cursor: pointer;
  transition:
    background-color 0.2s var(--ease),
    color 0.2s var(--ease);
}

button:hover {
  background: var(--raised);
  color: var(--text);
}
</style>
