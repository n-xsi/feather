"""The app icons, from mark.svg. Each size is drawn on its own with the bars on whole pixels, or they
blur together in the taskbar. Small ones use mark-small.svg, which has wider gaps. Needs Pillow.

    python assets/mkicon.py

Writes icon.png, icon128.png (window), icon.ico (exe) and macos/icon.icns, and icon.png and favicon.png
for the website.
"""
import re
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw

HERE = Path(__file__).parent
SITE = HERE.parent / "site" / "public"
TILE = (17, 17, 17, 255)
MARK = (255, 255, 255, 255)
# corner radius / width
ROUND = 76 / 336
SUPERSAMPLE = 16
# size: px from one bar to the next. That makes the mark about two thirds as high as the tile, and a
# bit more in small ones
SIZES = {256: 26, 128: 13, 64: 7, 48: 5, 40: 5, 32: 4, 24: 3, 20: 2, 16: 2}

Point = tuple[float, float]


def outline(name: str) -> tuple[float, list[list[Point]]]:
    """The width of the box (100 high), and the shapes as polygons. The paths only use M, L, C and Z."""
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
    """Points on a cubic curve, without the first."""
    out = []
    for t in (k / 40 for k in range(1, 41)):
        w = ((1 - t) ** 3, 3 * t * (1 - t) ** 2, 3 * t * t * (1 - t), t**3)
        out.append(tuple(sum(a * p[xy] for a, p in zip(w, points)) for xy in (0, 1)))
    return out


def draw(im: Image.Image, centre: Point, apart: float, start: float, name: str = "mark.svg") -> None:
    """As close to the centre as it gets with the bars on multiples of `start`."""
    wide, shapes = outline(name)
    # without the first bar, that one starts with a curve
    bars = sorted(min(x for x, _ in shape) for shape in shapes)[1:]
    unit = 3 * apart / (bars[-1] - bars[0])
    left = centre[0] - wide / 2 * unit
    first = left + bars[0] * unit
    left += round(first / start) * start - first
    top = centre[1] - 50 * unit
    mask = Image.new("1", im.size)
    for shape in shapes:
        # Pillow counts from pixel centres
        ImageDraw.Draw(mask).polygon([(left + x * unit - 0.5, top + y * unit - 0.5) for x, y in shape], fill=1)
    im.paste(MARK, mask=mask)


def icon(size: int, apart: int, shrunk: bool = False) -> Image.Image:
    """`shrunk`: it's shown smaller, and the bars are on whole pixels then."""
    n = SUPERSAMPLE
    im = Image.new("RGBA", (size * n, size * n), TILE[:3] + (0,))
    ImageDraw.Draw(im).rounded_rectangle((0, 0, size * n - 1, size * n - 1), size * n * ROUND, fill=TILE)
    middle = (size * n / 2, size * n / 2)
    name = "mark-small.svg" if shrunk or apart < 3 else "mark.svg"
    draw(im, middle, apart * n, (apart if shrunk else 1) * n, name)
    return im.resize((size, size), Image.BOX)


def mac_icon() -> Image.Image:
    """macOS icons have space around the tile, which gets 824 of 1024 px."""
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
    # Windows and browsers shrink these
    icon(128, 16, shrunk=True).save(HERE / "icon128.png")
    icon(64, 8, shrunk=True).save(SITE / "favicon.png")


if __name__ == "__main__":
    main()
