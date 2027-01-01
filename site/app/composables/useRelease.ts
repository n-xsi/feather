import type { Release } from '~~/server/api/release.get'

export function useRelease() {
  return useFetch<Release>('/api/release', { key: 'release' })
}

/** The visitor's system. Windows until the browser says otherwise. */
export function useSystem() {
  const system = useState<'windows' | 'mac' | 'linux'>('system', () => 'windows')
  onMounted(() => {
    const agent = navigator.userAgent
    // iPads claim to be Macs, but have a touchscreen
    if (/Macintosh/.test(agent) && navigator.maxTouchPoints < 2) system.value = 'mac'
    else if (/Linux/.test(agent) && !/Android/.test(agent)) system.value = 'linux'
  })
  return system
}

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
