import { readFile } from 'node:fs/promises'
import { resolve } from 'node:path'

// The dev server asks again for every page, and GitHub allows 60 requests an hour. Builds skip the cache.
export const release = defineCachedFunction(
  (path: string) =>
    $fetch<any>(`https://api.github.com/repos/${REPO}/releases/${path}`, {
      headers: { Accept: 'application/vnd.github+json', 'User-Agent': 'feather-site' },
    }),
  { name: 'release', getKey: (path: string) => path, maxAge: 3600, shouldBypassCache: () => !import.meta.dev },
)

export function repoFile(name: string) {
  return readFile(resolve(process.cwd(), '..', name), 'utf8')
}
