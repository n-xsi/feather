import type { Release } from '~~/server/api/release.get'

/** The latest release (fetched when the site is built). */
export function useRelease() {
  return useFetch<Release>('/api/release', { key: 'release' })
}

/** The download offered first: Windows, unless the visitor is on Linux. */
export function useDownload(rel: Ref<Release | undefined>) {
  const linux = useState('linux', () => false)
  onMounted(() => {
    linux.value = /Linux/.test(navigator.userAgent) && !/Android/.test(navigator.userAgent)
  })
  return computed(() => ({
    label: linux.value ? 'Download for Linux' : 'Download for Windows',
    url:
      (linux.value ? rel.value?.linuxUrl : rel.value?.setupUrl) ?? 'https://github.com/n-xsi/resona/releases/latest',
  }))
}

export function megabytes(bytes: number) {
  return bytes ? `${(bytes / 1_048_576).toFixed(1)} MB` : ''
}

export function shortDate(iso: string) {
  if (!iso) return ''
  return new Date(iso).toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' })
}
