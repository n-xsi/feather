export const songs = [
  { id: 'grey', title: 'kiss me', artist: 'Ariana Grande' },
  { id: 'green', title: 'Happiness', artist: 'Rex Orange County' },
  { id: 'gold', title: 'Chicago', artist: 'Michael Jackson' },
  { id: 'red', title: 'Illegal', artist: 'PinkPantheress' },
  { id: 'blue', title: 'BIRDS OF A FEATHER', artist: 'Billie Eilish' },
] as const

export type Song = (typeof songs)[number]['id']

/** What plays in the pictures. The page takes its colours from it (theme.css). */
export const useSong = () => useState<Song>('song', () => 'grey')
