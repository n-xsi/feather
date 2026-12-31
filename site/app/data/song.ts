/**
 * The song in the lyrics section. Its words belong to others, so they aren't kept here: they come from LRCLIB
 * when someone gets to them, as they do in the app.
 */
export const song = {
  title: 'Slowly',
  artist: 'Olivia Dean',
  /** Its number at LRCLIB, and the lines that are shown: the ones before the chorus, and the chorus. */
  lrclib: 3559281,
  lines: [4, 16],
  /** What the app's full-screen player takes from the cover (src/ui/palette.rs): red, green and blue, 0 to 1. */
  palette: [
    [0.6, 0.312, 0.158],
    [0.6, 0.483, 0.356],
    [0.165, 0.108, 0.074],
    [0.442, 0.363, 0.234],
  ],
}
