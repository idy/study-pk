"""Builds the Store cover, the icon and the screenshots folder from the project's art.

Usage: python3 store/make_art.py [SHOTS_DIR]
SHOTS_DIR holds the PNGs written by `STUDY_PK_CAPTURE=SHOTS_DIR ./target/debug/study-pk`.
Needs Pillow.
"""

import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
STORE = ROOT / "store"
POSES = ["idle", "attack", "special", "hit", "win"]
FONT = STORE / "fonts/NotoSansSC-Bold.otf"
GOLD = (255, 216, 77)
INK = (12, 8, 30)


def frames(char):
    """Cuts a hero's sheet into its five poses at full resolution."""
    sheet = Image.open(STORE / "sheets" / f"{char}.png").convert("RGBA")
    w, h = sheet.size
    alpha = sheet.getchannel("A").load()
    counts = [sum(1 for y in range(0, h, 2) if alpha[x, y] > 40) for x in range(w)]
    cuts, window = [0], w // 12
    for k in range(1, len(POSES)):
        c = w * k // len(POSES)
        cuts.append(min(range(c - window, c + window), key=lambda x: (counts[x], abs(x - c))))
    cuts.append(w)
    out = {}
    for k, pose in enumerate(POSES):
        region = sheet.crop((cuts[k], 0, cuts[k + 1], h))
        out[pose] = region.crop(region.getchannel("A").point(lambda v: 255 if v > 24 else 0).getbbox())
    return out


def fit_height(img, height):
    return img.resize((round(img.width * height / img.height), height), Image.LANCZOS)


def crop_16_9(img):
    w, h = img.size
    cw = min(w, round(h * 16 / 9))
    return img.crop(((w - cw) // 2, 0, (w - cw) // 2 + cw, h))


def title(draw, text, cx, y, size, fill):
    font = ImageFont.truetype(str(FONT), size)
    width = draw.textlength(text, font=font)
    draw.text((cx - width / 2, y), text, font=font, fill=fill, stroke_width=max(3, size // 18), stroke_fill=INK)


def cover():
    bg = crop_16_9(Image.open(STORE / "sheets/stage-palace.png").convert("RGB")).resize((1920, 1080), Image.LANCZOS)
    img = bg.convert("RGBA")
    shade = Image.new("RGBA", img.size, (8, 4, 24, 0))
    sd = ImageDraw.Draw(shade)
    for y in range(1080):
        sd.line([(0, y), (1920, y)], fill=(8, 4, 24, int(150 * max(0.0, (380 - y) / 380)) + 40))
    img.alpha_composite(shade)
    left = fit_height(frames("caocao")["attack"], 700)
    right = fit_height(frames("libai")["attack"], 700).transpose(Image.FLIP_LEFT_RIGHT)
    img.alpha_composite(left, (600 - left.width // 2 - 60, 1050 - left.height))
    img.alpha_composite(right, (1320 - right.width // 2 + 60, 1050 - right.height))
    draw = ImageDraw.Draw(img)
    title(draw, "知识擂台", 960, 40, 190, GOLD)
    title(draw, "STUDY PK", 960, 270, 70, (255, 240, 200))
    img.convert("RGB").save(STORE / "cover.png", optimize=True)


def icon():
    size = 1024
    img = Image.new("RGBA", (size, size), (0, 0, 0, 255))
    d = ImageDraw.Draw(img)
    d.polygon([(0, 0), (600, 0), (424, size), (0, size)], fill=(11, 58, 120, 255))
    d.polygon([(600, 0), (size, 0), (size, size), (424, size)], fill=(130, 14, 40, 255))
    for char, flip, cx in (("caocao", False, 270), ("libai", True, 754)):
        f = frames(char)["idle"]
        bust = f.crop((0, 0, f.width, round(f.height * 0.55)))
        bust = fit_height(bust, 900)
        if flip:
            bust = bust.transpose(Image.FLIP_LEFT_RIGHT)
        img.alpha_composite(bust, (cx - bust.width // 2, size - bust.height + 60))
    title(ImageDraw.Draw(img), "VS", size // 2, 330, 300, GOLD)
    out = img.convert("RGB")
    out.save(STORE / "icon.png", optimize=True)
    out.resize((512, 512), Image.LANCZOS).save(ROOT / "assets/icon.png", optimize=True)
    out.resize((64, 64), Image.LANCZOS).save(STORE / "icon-64-preview.png")


def screenshots(shots):
    dest = STORE / "screenshots"
    dest.mkdir(exist_ok=True)
    for path in sorted(Path(shots).glob("*.png")):
        Image.open(path).convert("RGB").save(dest / path.name, optimize=True)


if __name__ == "__main__":
    cover()
    icon()
    if len(sys.argv) > 1:
        screenshots(sys.argv[1])
    print("art written")
