<script setup lang="ts">
import type { RepoFile } from '~~/server/api/arch.get'

defineProps<{ files: RepoFile[] }>()

const size = (n: number) => (n >= 1_048_576 ? megabytes(n) : `${Math.max(1, Math.round(n / 1024))} KB`)
</script>

<template>
  <table>
    <tbody>
      <tr v-for="f in files" :key="f.name">
        <td>
          <a :href="`/arch/x86_64/${f.name}`"
            ><code>{{ f.name }}</code></a
          >
        </td>
        <td class="num">{{ size(f.size) }}</td>
        <td class="num date">{{ shortDate(f.updated) }}</td>
      </tr>
    </tbody>
  </table>
</template>

<style scoped>
table {
  border-collapse: collapse;
}

td {
  padding: 0.15rem 2rem 0.15rem 0;
  vertical-align: top;
}

td + td {
  color: var(--dim);
  text-align: right;
  white-space: nowrap;
}

@media (max-width: 720px) {
  td {
    padding-right: 1rem;
  }
  .date {
    display: none;
  }
}
</style>
