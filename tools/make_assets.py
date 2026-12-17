#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Mirrors the dark purple Bridge Lab UI: slider bench on the left, sagging
cable-stayed deck on the right, big deflection/stress/utilisation cards.
"""
import math
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#a78bfa"
ACCENT2 = "#7c3aed"
CYAN = "#22d3ee"


def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    path = f"/usr/share/fonts/truetype/dejavu/{name}"
    if os.path.exists(path):
        return ImageFont.truetype(path, size)
    return ImageFont.load_default()


def hx(c):
    return tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))


def deck_y(x, x0, x1, y, sag):
    u = (x - (x0 + x1) / 2) / ((x1 - x0) / 2)
    return y + sag * max(0.0, 1 - u * u)


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (18, 8, 31))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(int(18 + 14 * y / H), int(8 + 6 * y / H), int(31 + 26 * y / H)))
    d.ellipse([-180, -220, 420, 320], fill=hx(ACCENT2) + (70,))
    d.ellipse([820, 420, 1360, 900], fill=hx(ACCENT) + (45,))
    # header pills
    d.rounded_rectangle([48, 36, 520, 92], 28, fill=(255, 255, 255, 18), outline=(255, 255, 255, 45))
    d.text((72, 50), "ARA 1079 · Bridge Lab", font=font(26, True), fill=(245, 240, 255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=hx(ACCENT) if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True), fill=(30, 16, 51) if i == 0 else (237, 233, 254))
    d.text((52, 116), "Load · span · wind — watch the deck sag", font=font(30, True), fill=(245, 240, 255))
    # hero panel
    d.rounded_rectangle([48, 172, 1152, 566], 32, fill=(255, 255, 255, 16), outline=hx(ACCENT) + (120,), width=2)
    # slider bench (left)
    sliders = [("LOAD", "45 t", 0.30 + 0.25 * t), ("SPAN", "38 m", 0.39), ("WIND", "65 km/h", 0.36 + 0.1 * math.sin(t * 6.28))]
    for i, (lab, val, pos) in enumerate(sliders):
        y = 226 + i * 104
        d.text((82, y), lab, font=font(20, True), fill=(205, 188, 245))
        d.text((238, y - 6), val, font=font(26, True), fill=hx(ACCENT))
        d.rounded_rectangle([82, y + 42, 332, y + 56], 7, fill=(255, 255, 255, 40))
        kx = 82 + 250 * max(0.02, min(0.98, pos))
        d.rounded_rectangle([82, y + 42, kx, y + 56], 7, fill=hx(ACCENT))
        d.ellipse([kx - 15, y + 34, kx + 15, y + 64], fill=(245, 240, 255), outline=hx(ACCENT2), width=4)
    # bridge schematic (right)
    x0, x1, ydeck = 400, 1110, 392
    sag = 16 + 46 * t
    d.line([(x0, ydeck), (x1, ydeck)], fill=hx(ACCENT) + (140,), width=3)
    for tx in (560, 950):
        d.rounded_rectangle([tx - 9, 222, tx + 9, 470], 8, fill=hx(ACCENT2))
        for dx in (-130, -80, -35, 35, 80, 130):
            x = tx + dx
            d.line([(tx, 232), (x, deck_y(x, x0, x1, ydeck, sag))], fill=(196, 181, 253, 210), width=3)
    pts = [(x0 + i * 5, deck_y(x0 + i * 5, x0, x1, ydeck, sag)) for i in range(int((x1 - x0) / 5) + 1)]
    d.line(pts, fill=hx(ACCENT), width=13, joint="curve")
    cx = (x0 + x1) // 2
    cy = ydeck + sag
    d.rounded_rectangle([cx - 52, cy - 56, cx + 34, cy - 16], 9, fill=hx(CYAN))
    d.rounded_rectangle([cx + 34, cy - 42, cx + 68, cy - 16], 8, fill=(103, 232, 249))
    for wx in (cx - 28, cx + 42):
        d.ellipse([wx - 12, cy - 20, wx + 12, cy + 4], fill=(30, 16, 51), outline=(233, 213, 255), width=4)
    d.line([(cx, ydeck), (cx, cy)], fill=(250, 204, 21), width=4)
    d.polygon([(cx, cy + 12), (cx - 9, cy - 4), (cx + 9, cy - 4)], fill=(250, 204, 21))
    for i, wy in enumerate((262, 300, 338)):
        wl = 46 + 26 * math.sin(t * 6.28 + i)
        d.line([(412, wy), (412 + wl, wy)], fill=(103, 232, 249, 220), width=5)
        d.polygon([(424 + wl, wy), (408 + wl, wy - 8), (408 + wl, wy + 8)], fill=(103, 232, 249))
    for px in (x0 - 6, x1 - 28):
        d.rounded_rectangle([px, 470, px + 34, 536], 7, fill=(76, 29, 149))
    wave = [(400 + i * 6, 528 + 7 * math.sin(i / 6 + t * 6)) for i in range(118)]
    d.line(wave, fill=(56, 189, 248, 190), width=5)
    # metric cards (values for the default 45 t / 38 m / 65 km/h experiment)
    cards = [("DEFLECTION", "54.47 mm"), ("STRESS", "179.4 MPa"), ("UTILISATION", "50.5%")]
    for i, (lab, val) in enumerate(cards):
        x = 48 + i * 376
        d.rounded_rectangle([x, 590, x + 352, 706], 28, fill=(255, 255, 255, 18), outline=hx(ACCENT) + (110,), width=2)
        d.text((x + 28, 608), lab, font=font(19, True), fill=hx(ACCENT))
        d.text((x + 28, 638), val, font=font(42, True), fill=(255, 255, 255))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
