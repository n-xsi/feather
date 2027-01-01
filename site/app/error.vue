<script setup lang="ts">
import type { NuxtError } from '#app'

const props = defineProps<{ error: NuxtError }>()
const title = computed(() => (props.error.statusCode === 404 ? 'Page not found' : 'Something went wrong'))
useHead({ title: () => `${title.value}, Feather` })
</script>

<template>
  <NuxtLayout>
    <div class="page">
      <div class="wrap">
        <h1>{{ title }}</h1>
        <p>Try the <a href="/">front page</a>.</p>
      </div>
    </div>
  </NuxtLayout>
</template>
