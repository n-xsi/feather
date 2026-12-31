"""Draws the installer's wizard images: the tall welcome-page image (the mark on the icon's
grey) and the small corner image (the app's icon), each at 100% and 200%. Needs Pillow.

    python installer/mkimages.py
"""
import sys
from pathlib import Path

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE.parent / "assets"))

from mkicon import SUPERSAMPLE, TILE, draw, icon  # noqa: E402
from PIL import Image  # noqa: E402


def main() -> None:
    n = SUPERSAMPLE
    for scale in (1, 2):
        w, h = 164 * scale, 314 * scale
        tall = Image.new("RGBA", (w * n, h * n), TILE)
        draw(tall, (w * n / 2, h * n * 0.4), 18 * scale * n, n)
        tall.resize((w, h), Image.BOX).save(HERE / f"wizard-{scale}x.png")
        icon(58 * scale, 6 * scale).save(HERE / f"wizard-small-{scale}x.png")


if __name__ == "__main__":
    main()
