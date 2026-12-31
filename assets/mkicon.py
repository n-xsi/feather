"""Generates the Feather icons: the mark (mark.svg) in white on a near-black tile.

Every size is drawn on its own, supersampled and then reduced. The bars of the feather stand a
whole number of pixels apart and start on whole pixels, which keeps them apart on the taskbar. The
smallest icons, and those that get shrunk, have wider gaps (mark-small.svg). Needs Pillow.

    python assets/mkicon.py

Writes icon.png (256), icon128.png (window icon), icon.ico (exe icon) and macos/icon.icns (app icon)
here, and the website's icon.png and favicon.png.
"""
import re
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw

HERE = Path(__file__).parent
SITE = HERE.parent / "site" / "public"
TILE = (17, 17, 17, 255)
MARK = (255, 255, 255, 255)
# The tile's rounded corners, as a part of its width.
ROUND = 76 / 336
SUPERSAMPLE = 16
# How many pixels apart the bars stand in each size. The mark is as large as that makes it: about
# two thirds of the tile's height, and more in the icons that are seen small.
SIZES = {256: 26, 128: 13, 64: 7, 48: 5, 40: 5, 32: 4, 24: 3, 20: 2, 16: 2}

Point = tuple[float, float]


def outline(name: str) -> tuple[float, list[list[Point]]]:
    """A cut of the mark as polygons, in a box 100 high, and how wide that box is. Its path has only
    moves, lines, cubic curves and closing lines."""
    svg = (HERE / name).read_text("utf-8")
    shapes: list[list[Point]] = []
    for command, numbers in re.findall(r"([MLC])([^MLCZ]+)", re.search(r' d="([^"]+)"', svg)[1]):
        n = [float(v) for v in re.findall(r"-?(?:\d+\.?\d*|\.\d+)", numbers)]
        at = list(zip(n[::2], n[1::2]))
        if command == "M":
            shapes.append(at)
        elif command == "L":
            shapes[-1] += at
        else:
            for i in range(0, len(at), 3):
                shapes[-1] += curve(shapes[-1][-1], *at[i : i + 3])
    return float(re.search(r'viewBox="0 0 (\d+) 100"', svg)[1]), shapes


def curve(*points: Point) -> list[Point]:
    """Points along a cubic curve, without its first."""
    out = []
    for t in (k / 40 for k in range(1, 41)):
        w = ((1 - t) ** 3, 3 * t * (1 - t) ** 2, 3 * t * t * (1 - t), t**3)
        out.append(tuple(sum(a * p[xy] for a, p in zip(w, points)) for xy in (0, 1)))
    return out


def draw(im: Image.Image, centre: Point, apart: float, start: float, name: str = "mark.svg") -> None:
    """The mark, its bars `apart` from each other and each of them on a multiple of `start`. That
    puts it in the middle of its place, or right beside it."""
    wide, shapes = outline(name)
    # Where the four bars after the first begin. The first is rounded there.
    bars = sorted(min(x for x, _ in shape) for shape in shapes)[1:]
    unit = 3 * apart / (bars[-1] - bars[0])
    left = centre[0] - wide / 2 * unit
    first = left + bars[0] * unit
    left += round(first / start) * start - first
    top = centre[1] - 50 * unit
    mask = Image.new("1", im.size)
    for shape in shapes:
        # Pillow counts from the middle of each pixel.
        ImageDraw.Draw(mask).polygon([(left + x * unit - 0.5, top + y * unit - 0.5) for x, y in shape], fill=1)
    im.paste(MARK, mask=mask)


def icon(size: int, apart: int, shrunk: bool = False) -> Image.Image:
    """If it will be shown `shrunk`, the bars are where they'll be on whole pixels then."""
    n = SUPERSAMPLE
    im = Image.new("RGBA", (size * n, size * n), TILE[:3] + (0,))
    ImageDraw.Draw(im).rounded_rectangle((0, 0, size * n - 1, size * n - 1), size * n * ROUND, fill=TILE)
    middle = (size * n / 2, size * n / 2)
    name = "mark-small.svg" if shrunk or apart < 3 else "mark.svg"
    draw(im, middle, apart * n, (apart if shrunk else 1) * n, name)
    return im.resize((size, size), Image.BOX)


def mac_icon() -> Image.Image:
    """Apps on macOS have some space around their tile: 824 of 1024 pixels are for it."""
    im = Image.new("RGBA", (1024, 1024), TILE[:3] + (0,))
    im.paste(icon(824, 84), (100, 100))
    return im


def main() -> None:
    largest, *others = [icon(size, apart) for size, apart in SIZES.items()]
    largest.save(HERE / "icon.ico", format="ICO", sizes=[(s, s) for s in SIZES], append_images=others)
    for folder in (HERE, SITE):
        largest.save(folder / "icon.png")
    (HERE / "macos").mkdir(exist_ok=True)
    mac_icon().save(HERE / "macos" / "icon.icns")
    # Windows and browsers shrink these two.
    icon(128, 16, shrunk=True).save(HERE / "icon128.png")
    icon(64, 8, shrunk=True).save(SITE / "favicon.png")


if __name__ == "__main__":
    main()
