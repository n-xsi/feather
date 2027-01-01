<script setup lang="ts">
const { data: rel } = await useRelease()
const system = useSystem()

const systems = computed(() => {
  const r = rel.value
  return [
    {
      id: 'windows',
      name: 'Windows',
      needs: '10 or 11',
      files: [
        { name: 'Installer', url: r?.setupUrl, size: r?.setupSize },
        { name: 'Zip', url: r?.zipUrl, size: r?.zipSize },
      ],
    },
    {
      id: 'mac',
      name: 'Mac',
      needs: 'Apple silicon, macOS 13 or newer',
      files: [{ name: 'Disk image', url: r?.macUrl, size: r?.macSize }],
    },
    {
      id: 'linux',
      name: 'Linux',
      needs: '64-bit, glibc 2.35 or newer',
      files: [{ name: 'Zip', url: r?.linuxUrl, size: r?.linuxSize }],
    },
  ]
})
</script>

<template>
  <section id="download" class="wrap">
    <h2>Download</h2>
    <p v-if="rel?.version">
      Version {{ rel.version }}<template v-if="rel.date">, {{ shortDate(rel.date) }}</template>
    </p>
    <div class="systems">
      <div v-for="s in systems" :key="s.id">
        <h3>{{ s.name }}</h3>
        <p>{{ s.needs }}</p>
        <div class="files">
          <a
            v-for="(f, i) in s.files"
            :key="f.name"
            class="btn"
            :class="{ 'btn-main': !i && s.id === system }"
            :href="f.url"
          >
            {{ f.name }} <span class="num">{{ megabytes(f.size ?? 0) }}</span>
          </a>
          <NuxtLink v-if="s.id === 'linux'" class="btn" to="/arch">Arch repository</NuxtLink>
        </div>
      </div>
    </div>
    <p>
      Windows and macOS warn you the first time, because Feather isn’t signed.
      <NuxtLink to="/setup">What to click</NuxtLink>
    </p>
  </section>
</template>

<style scoped>
section {
  margin-top: 8rem;
}

p {
  color: var(--dim);
}

h2 + p {
  margin-top: 0.3rem;
}

h3 {
  font-size: 1.5rem;
  letter-spacing: -0.02em;
}

.systems {
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  gap: 2rem 3rem;
  margin: 2.25rem 0 2rem;
}

.files {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  margin-top: 1rem;
}

.num {
  font-weight: 450;
}

@media (max-width: 860px) {
  section {
    margin-top: 6rem;
  }
  .systems {
    display: grid;
  }
}
</style>
