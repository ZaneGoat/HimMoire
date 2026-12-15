"""Create the HimMoire app icon (multi-size ICO plus a large PNG preview)."""

from math import cos, sin, pi
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter


ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets"
S = 512


def cubic(p0, p1, p2, p3, steps=100):
    points = []
    for i in range(steps + 1):
        t = i / steps
        u = 1.0 - t
        points.append((
            u**3 * p0[0] + 3 * u**2 * t * p1[0] + 3 * u * t**2 * p2[0] + t**3 * p3[0],
            u**3 * p0[1] + 3 * u**2 * t * p1[1] + 3 * u * t**2 * p2[1] + t**3 * p3[1],
        ))
    return points


def main():
    base = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    mask = Image.new("L", (S, S), 0)
    md = ImageDraw.Draw(mask)
    md.rounded_rectangle((24, 24, S - 24, S - 24), radius=112, fill=255)

    bg = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    pixels = bg.load()
    for y in range(S):
        for x in range(S):
            dx, dy = (x - S * 0.5) / 360, (y - S * 0.43) / 360
            glow = max(0.0, 1.0 - (dx * dx + dy * dy) ** 0.5)
            t = y / (S - 1)
            pixels[x, y] = (
                int(7 + 15 * glow + 4 * (1 - t)),
                int(11 + 24 * glow + 5 * (1 - t)),
                int(20 + 42 * glow + 10 * (1 - t)),
                255,
            )
    base.alpha_composite(bg)
    base.putalpha(mask)

    glow = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    eyes = [(174, 208), (338, 208)]
    cyan = (128, 232, 255, 220)
    violet = (194, 144, 255, 190)
    white = (234, 246, 255, 235)
    for index, (cx, cy) in enumerate(eyes):
        for radius in range(24, 107, 12):
            color = cyan if (radius // 12 + index) % 2 == 0 else violet
            gd.ellipse((cx - radius, cy - radius, cx + radius, cy + radius), outline=color, width=8)
    glow = glow.filter(ImageFilter.GaussianBlur(13))
    base.alpha_composite(glow)

    art = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(art)

    # Fine interference rings echo the face renderer while staying legible at icon size.
    for index, (cx, cy) in enumerate(eyes):
        for radius in range(24, 107, 12):
            color = cyan if (radius // 12 + index) % 2 == 0 else violet
            d.ellipse((cx - radius, cy - radius, cx + radius, cy + radius), outline=color, width=3)
        d.ellipse((cx - 17, cy - 17, cx + 17, cy + 17), fill=(5, 10, 20, 245))
        d.ellipse((cx - 8, cy - 10, cx + 2, cy), fill=white)

    for p0, p1, p2, p3 in [
        ((111, 131), (144, 103), (185, 104), (211, 126)),
        ((301, 126), (327, 104), (369, 103), (401, 131)),
    ]:
        pts = cubic(p0, p1, p2, p3)
        d.line(pts, fill=(133, 211, 255, 210), width=9, joint="curve")
        d.line(pts, fill=(235, 246, 255, 235), width=3, joint="curve")

    smile = cubic((156, 341), (197, 394), (315, 394), (356, 341))
    d.line(smile, fill=(169, 124, 250, 210), width=12, joint="curve")
    d.line(smile, fill=(222, 240, 255, 245), width=5, joint="curve")

    # A restrained frame gives the mark a crisp silhouette on light and dark desktops.
    frame = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    fd = ImageDraw.Draw(frame)
    fd.rounded_rectangle((25, 25, S - 25, S - 25), radius=111,
                         outline=(174, 209, 255, 110), width=3)
    base.alpha_composite(art)
    base.alpha_composite(frame)

    # Keep transparent corners when layering the art and frame.
    base.putalpha(Image.composite(base.getchannel("A"), Image.new("L", (S, S), 0), mask))
    base.save(OUT / "HimMoire.png")
    base.save(OUT / "HimMoire.ico", format="ICO",
              sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])


if __name__ == "__main__":
    main()
