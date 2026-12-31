import type { Release } from '~~/server/api/release.get'

/** The latest release (fetched when the site is built). */
export function useRelease() {
  return useFetch<Release>('/api/release', { key: 'release' })
}

/** The visitor's system: Windows, unless it's known to be another one Feather runs on. */
export function useSystem() {
  const system = useState<'windows' | 'mac' | 'linux'>('system', () => 'windows')
  onMounted(() => {
    const agent = navigator.userAgent
    // An iPad says it's a Mac, but has a touchscreen.
    if (/Macintosh/.test(agent) && navigator.maxTouchPoints < 2) system.value = 'mac'
    else if (/Linux/.test(agent) && !/Android/.test(agent)) system.value = 'linux'
  })
  return system
}

/** The download offered first: the one for the visitor's system. */
export function useDownload(rel: Ref<Release | undefined>) {
  const system = useSystem()
  return computed(() => {
    const [name, url] = {
      windows: ['Windows', rel.value?.setupUrl],
      mac: ['Mac', rel.value?.macUrl],
      linux: ['Linux', rel.value?.linuxUrl],
    }[system.value]
    return { label: `Download for ${name}`, url: url ?? `${REPO_URL}/releases/latest` }
  })
}

export function megabytes(bytes: number) {
  return bytes ? `${(bytes / 1_048_576).toFixed(1)} MB` : ''
}

export function shortDate(iso: string) {
  if (!iso) return ''
  return new Date(iso).toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' })
}
