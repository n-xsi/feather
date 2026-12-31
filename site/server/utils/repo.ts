import { readFile } from 'node:fs/promises'
import { resolve } from 'node:path'

/**
 * One of the repository's releases, from GitHub. The dev server keeps the answer for an hour: it asks for every
 * page it shows, and GitHub only answers 60 times an hour. A build always asks again, or it could miss a release
 * that's only just out.
 */
export const release = defineCachedFunction(
  (path: string) =>
    $fetch<any>(`https://api.github.com/repos/${REPO}/releases/${path}`, {
      headers: { Accept: 'application/vnd.github+json', 'User-Agent': 'feather-site' },
    }),
  { name: 'release', getKey: (path: string) => path, maxAge: 3600, shouldBypassCache: () => !import.meta.dev },
)

/** A file from the Feather repository, which this site lives in (site/ is one level down). */
export function repoFile(name: string) {
  return readFile(resolve(process.cwd(), '..', name), 'utf8')
}
