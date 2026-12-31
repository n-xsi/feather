<script setup lang="ts">
import type { RepoFile } from '~~/server/api/arch.get'

defineProps<{ files: RepoFile[] }>()

const size = (n: number) => (n >= 1_048_576 ? megabytes(n) : `${Math.max(1, Math.round(n / 1024))} KB`)
</script>

<template>
  <table>
    <thead class="sr">
      <tr>
        <th>Name</th>
        <th>Size</th>
        <th>Updated</th>
      </tr>
    </thead>
    <tbody>
      <tr v-for="f in files" :key="f.name">
        <td>
          <a :href="`/arch/x86_64/${f.name}`"
            ><code>{{ f.name }}</code></a
          >
        </td>
        <td class="num">{{ size(f.size) }}</td>
        <td class="num">{{ shortDate(f.updated) }}</td>
      </tr>
    </tbody>
  </table>
</template>

<style scoped>
table {
  width: 100%;
  border-collapse: collapse;
}

td {
  padding: 0 0 0.55rem;
  vertical-align: top;
}

td a {
  text-decoration: none;
}

td a:hover {
  text-decoration: underline;
}

td code {
  color: var(--text);
  overflow-wrap: anywhere;
}

td + td {
  padding-left: 1.5rem;
  text-align: right;
  white-space: nowrap;
}

@media (max-width: 760px) {
  td:last-child {
    display: none;
  }
}
</style>
