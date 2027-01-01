// The pacman repository is the "arch" release on GitHub.

export interface RepoFile {
  name: string
  size: number
  updated: string
}

export default defineEventHandler(async (): Promise<RepoFile[]> => {
  try {
    const r = await release('tags/arch')
    return (r.assets ?? [])
      // the index under its old name
      .filter((a: any) => !a.name.startsWith('resona.'))
      .map((a: any) => ({ name: a.name, size: a.size, updated: a.updated_at }))
      .sort((a: RepoFile, b: RepoFile) => a.name.localeCompare(b.name))
  } catch {
    return []
  }
})
