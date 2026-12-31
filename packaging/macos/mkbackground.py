"""Draws what's behind the icons in the disk image's window: an arrow from the app to the folder it
goes in. The folder is drawn too, because macOS 26 shows none for a link to /Applications; where
macOS does, its own covers this one. Needs Pillow.

    python packaging/macos/mkbackground.py

Writes assets/macos/dmg.png and dmg@2x.png.
"""
from pathlib import Path

from PIL import Image, ImageDraw

OUT = Path(__file__).parents[2] / "assets" / "macos"
SIZE = (560, 360)
SUPERSAMPLE = 8
# Finder writes the names in black over a picture, so it's a light one.
BACK = (236, 236, 239)
ARROW = (150, 150, 158)
FOLDER, FRONT, SIGN = (92, 165, 214), (122, 192, 236), (70, 140, 190)
# The middles of the icons, as in dmg.py.
APP, APPS = (150, 160), (410, 160)


def draw() -> Image.Image:
    n = SUPERSAMPLE
    im = Image.new("RGB", (SIZE[0] * n, SIZE[1] * n), BACK)
    d = ImageDraw.Draw(im)

    def box(x0: float, y0: float, x1: float, y1: float, round_: float, fill: tuple) -> None:
        d.rounded_rectangle((x0 * n, y0 * n, x1 * n, y1 * n), round_ * n, fill=fill)

    def line(points: list[tuple[float, float]], wide: float, fill: tuple) -> None:
        d.line([(x * n, y * n) for x, y in points], fill=fill, width=int(wide * n))
        for x, y in points:
            box(x - wide / 2, y - wide / 2, x + wide / 2, y + wide / 2, wide / 2, fill)

    middle, y = (APP[0] + APPS[0]) / 2, APP[1]
    line([(middle - 24, y), (middle + 22, y)], 5, ARROW)
    line([(middle + 6, y - 17), (middle + 23, y), (middle + 6, y + 17)], 5, ARROW)

    x, y = APPS
    box(x - 48, y - 40, x - 4, y, 7, FOLDER)
    box(x - 48, y - 31, x + 48, y + 38, 7, FOLDER)
    box(x - 48, y - 20, x + 48, y + 39, 7, FRONT)
    # An A of three strokes, as on the system's.
    line([(x - 13, y + 24), (x + 1, y - 5)], 4, SIGN)
    line([(x - 1, y - 5), (x + 13, y + 24)], 4, SIGN)
    line([(x - 17, y + 15), (x + 17, y + 15)], 4, SIGN)
    return im


def main() -> None:
    im = draw()
    for name, scale in (("dmg.png", 1), ("dmg@2x.png", 2)):
        im.resize((SIZE[0] * scale, SIZE[1] * scale), Image.LANCZOS).save(OUT / name, dpi=(72 * scale, 72 * scale))


if __name__ == "__main__":
    main()
