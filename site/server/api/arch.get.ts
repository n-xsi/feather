// The files in Feather's pacman repository (the "arch" release), looked up when the site is built.

export interface RepoFile {
  name: string
  size: number
  updated: string
}

export default defineEventHandler(async (): Promise<RepoFile[]> => {
  try {
    const r = await release('tags/arch')
    return (r.assets ?? [])
      // The same index under its old name, for whoever added the repository before 0.6.0.
      .filter((a: any) => !a.name.startsWith('resona.'))
      .map((a: any) => ({ name: a.name, size: a.size, updated: a.updated_at }))
      .sort((a: RepoFile, b: RepoFile) => a.name.localeCompare(b.name))
  } catch {
    return []
  }
})
