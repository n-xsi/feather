<script setup lang="ts">
import type { NuxtError } from '#app'

const props = defineProps<{ error: NuxtError }>()
const missing = computed(() => props.error.statusCode === 404)
useHead({ title: () => (missing.value ? 'Page not found, Resona' : 'Something went wrong, Resona') })
</script>

<template>
  <NuxtLayout>
    <div class="wrap page">
      <h1>{{ missing ? 'There’s no page here' : 'This page didn’t load' }}</h1>
      <p class="lede">
        {{ missing ? 'The address may have changed, or have a typo in it.' : 'Reloading it may help.' }}
        Everything about Resona is on the <a href="/">front page</a>.
      </p>
    </div>
  </NuxtLayout>
</template>
