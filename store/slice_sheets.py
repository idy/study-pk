import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw

POSES = ["idle", "attack", "special", "hit", "win"]
CHARS = ["caocao", "newton", "napoleon", "mulan", "davinci", "libai"]
IDLE_HEIGHT = 360


def column_counts(alpha, width, height):
    data = alpha.load()
    return [sum(1 for y in range(0, height, 2) if data[x, y] > 40) for x in range(width)]


def find_cuts(counts, width, parts):
    cuts = [0]
    window = width // 12
    for k in range(1, parts):
        center = width * k // parts
        lo, hi = center - window, center + window
        best = min(range(lo, hi), key=lambda x: (counts[x], abs(x - center)))
        cuts.append(best)
    cuts.append(width)
    return cuts


def foot_anchor(frame):
    alpha = frame.getchannel("A")
    width, height = frame.size
    data = alpha.load()
    band = max(4, height // 14)
    xs = [x for y in range(height - band, height) for x in range(width) if data[x, y] > 128]
    return (min(xs) + max(xs)) / 2 if xs else width / 2


def main(root):
    root = Path(root)
    out_root = root / "art" / "fighters"
    manifest = {}
    previews = []
    for char in CHARS:
        sheet = Image.open(root / "art" / "sheets" / f"{char}.png").convert("RGBA")
        width, height = sheet.size
        alpha = sheet.getchannel("A")
        cuts = find_cuts(column_counts(alpha, width, height), width, len(POSES))
        frames = []
        for k, pose in enumerate(POSES):
            region = sheet.crop((cuts[k], 0, cuts[k + 1], height))
            bbox = region.getchannel("A").point(lambda v: 255 if v > 24 else 0).getbbox()
            frames.append(region.crop(bbox))
        scale = IDLE_HEIGHT / frames[0].size[1]
        (out_root / char).mkdir(parents=True, exist_ok=True)
        manifest[char] = {}
        for pose, frame in zip(POSES, frames):
            size = (max(1, round(frame.size[0] * scale)), max(1, round(frame.size[1] * scale)))
            frame = frame.resize(size, Image.LANCZOS)
            frame.save(out_root / char / f"{pose}.png", optimize=True)
            manifest[char][pose] = {"w": size[0], "h": size[1], "ax": round(foot_anchor(frame), 1)}
        preview = sheet.copy()
        draw = ImageDraw.Draw(preview)
        for x in cuts[1:-1]:
            draw.line([(x, 0), (x, height)], fill=(0, 255, 0, 255), width=4)
        previews.append(preview)
    (out_root / "manifest.json").write_text(json.dumps(manifest, indent=1))
    (out_root / "manifest.js").write_text("window.FRAMES = " + json.dumps(manifest, separators=(",", ":")) + ";\n")
    board = Image.new("RGBA", (previews[0].size[0], sum(p.size[1] for p in previews)), (40, 30, 60, 255))
    y = 0
    for p in previews:
        board.alpha_composite(p, (0, y))
        y += p.size[1]
    board.convert("RGB").resize((board.size[0] // 2, board.size[1] // 2)).save("/tmp/word-duel-cuts.jpg", quality=80)

    stage = Image.open(root / "art" / "sheets" / "stage.png").convert("RGB")
    stage.resize((1600, round(stage.size[1] * 1600 / stage.size[0])), Image.LANCZOS).save(root / "art" / "stage.jpg", quality=86)


if __name__ == "__main__":
    main(sys.argv[1])
