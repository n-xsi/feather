import type { RouterConfig } from '@nuxt/schema'

const calm = import.meta.client && matchMedia('(prefers-reduced-motion: reduce)').matches

export default { scrollBehaviorType: calm ? 'auto' : 'smooth' } satisfies RouterConfig
