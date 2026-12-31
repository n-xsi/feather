// The latest release, looked up once when the site is built.

export interface Release {
  version: string
  date: string
  setupUrl: string
  setupSize: number
  zipUrl: string
  zipSize: number
  macUrl: string
  macSize: number
  linuxUrl: string
  linuxSize: number
}

export default defineEventHandler(async (): Promise<Release> => {
  const page = `${REPO_URL}/releases/latest`
  try {
    const r = await release('latest')
    const asset = (end: string) => r.assets?.find((a: any) => a.name.endsWith(end))
    const setup = asset('-setup.exe')
    // The second names are what releases before 0.6.0 have. Later ones have both: old copies update from those.
    const zip = asset('-windows.zip') ?? asset('-windows-x64.zip')
    const linux = asset('-linux.zip') ?? asset('-linux-x86_64.zip')
    const mac = asset('-macos.dmg')
    return {
      version: String(r.tag_name).replace(/^v/, ''),
      date: r.published_at,
      setupUrl: setup?.browser_download_url ?? page,
      setupSize: setup?.size ?? 0,
      zipUrl: zip?.browser_download_url ?? page,
      zipSize: zip?.size ?? 0,
      macUrl: mac?.browser_download_url ?? page,
      macSize: mac?.size ?? 0,
      linuxUrl: linux?.browser_download_url ?? page,
      linuxSize: linux?.size ?? 0,
    }
  } catch {
    // Offline: fall back to the version in Cargo.toml and the releases page.
    const cargo = await repoFile('Cargo.toml').catch(() => '')
    const version = cargo.match(/^version = "(.+)"/m)?.[1] ?? ''
    return {
      version,
      date: '',
      setupUrl: page,
      setupSize: 0,
      zipUrl: page,
      zipSize: 0,
      macUrl: page,
      macSize: 0,
      linuxUrl: page,
      linuxSize: 0,
    }
  }
})
