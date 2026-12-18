#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#f472b6"; ACCENT2 = "#34d399"; HERO = "teapot"
TITLE = "ARA 1923 · Tea Ceremony Notebook"; SUB = "Teapot steam curls"; CARDS = [('TEAS', '4 teas'), ('BEST SCORE', '100/100'), ('INFUSIONS', '12 total')]
def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2], 16) for i in (1, 3, 5))
def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (7, 11, 20)); d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(7+int(8*y/H), 11+int(12*y/H), 20+int(18*y/H)))
    d.ellipse([-200, -240, 440, 300], fill=hx(ACCENT)+(52,))
    d.ellipse([840, 430, 1380, 920], fill=hx(ACCENT2)+(42,))
    d.rounded_rectangle([48, 36, 700, 92], 28, fill=(255,255,255,18), outline=(255,255,255,45))
    d.text((72, 50), TITLE, font=font(25, True), fill=(238,246,255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i*72
        d.rounded_rectangle([x, 36, x+60, 92], 28, fill=hx(ACCENT) if i == 0 else (255,255,255,20))
        d.text((x+16, 52), lab, font=font(20, True), fill=(10,14,22) if i == 0 else (220,232,245))
    d.text((52, 118), SUB, font=font(29, True), fill=(240,248,255))
    d.rounded_rectangle([48, 180, 700, 690], 32, fill=(255,255,255,16), outline=(255,255,255,50), width=2)
    if HERO == "butcher":
        zones = [("CHUCK", 120, 300, 250, 470), ("RIB", 258, 285, 390, 470), ("LOIN", 398, 285, 520, 470), ("ROUND", 528, 300, 640, 470)]
        d.ellipse([70, 330, 190, 450], fill=(255,255,255,26), outline=hx(ACCENT), width=4)
        for i, (lab, x0, y0, x1, y1) in enumerate(zones):
            hot = i == int(t*4) % 4
            d.rounded_rectangle([x0, y0, x1, y1], 26, fill=hx(ACCENT)+(200,) if hot else (255,255,255,30), outline=(255,255,255,90), width=2)
            for k in range(3):
                yy = y0 + 45 + k*42
                d.line([(x0+18, yy), (x1-18, yy-14)], fill=(255,255,255,70), width=5)
            d.text((x0+16, y1-42), lab, font=font(20, True), fill=(10,14,22) if hot else (235,242,250))
        for x in (92, 150, 560, 620):
            d.line([(x, 470), (x, 610)], fill=hx(ACCENT2), width=16)
            d.line([(x-16, 610), (x+16, 610)], fill=hx(ACCENT2), width=10)
        d.line([(640, 330), (688, 470)], fill=hx(ACCENT), width=8)
        d.text((92, 630), "54 C  medium-rare  -  rest 10 min", font=font(23, True), fill=hx(ACCENT))
    elif HERO == "wedges":
        cols = [hx(ACCENT), (251,191,36), (244,114,182), (74,222,128), (167,139,250)]
        cx, cy, r = 374, 435, 205
        d.ellipse([cx-r-26, cy-r-26, cx+r+26, cy+r+26], fill=(120,72,20,255))
        d.ellipse([cx-r-8, cy-r-8, cx+r+8, cy+r+8], fill=(160,102,36,255))
        start = -90 + t*60
        for i, frac in enumerate([0.26, 0.22, 0.2, 0.17, 0.15]):
            d.pieslice([cx-r, cy-r, cx+r, cy+r], start, start+frac*360-3, fill=cols[i]+(235,))
            start += frac*360
        d.ellipse([cx-52, cy-52, cx+52, cy+52], fill=(10,16,26,255), outline=(255,255,255,160), width=3)
        d.text((cx-30, cy-16), "5", font=font(40, True), fill=(255,255,255))
        d.text((92, 652), "balance 92/100  -  270 g for 6 guests", font=font(23, True), fill=hx(ACCENT))
    elif HERO == "spiral":
        cx, cy = 374, 400
        pts = []
        for i in range(220):
            a = i/220*math.pi*7 + t*2.2; rr = 8 + i/220*185
            pts.append((cx+rr*math.cos(a), cy+rr*math.sin(a)*0.82))
        d.line(pts, fill=hx(ACCENT), width=13, joint="curve")
        d.polygon([(cx-120, cy+150), (cx+120, cy+150), (cx+42, cy+238), (cx-42, cy+238)], outline=hx(ACCENT2), width=7)
        d.line([(cx, cy+238), (cx, cy+262)], fill=hx(ACCENT2), width=7)
        d.text((92, 642), "1:16  -  93 C  -  extraction 20.1%", font=font(23, True), fill=hx(ACCENT))
    elif HERO == "teapot":
        for k in range(3):
            x = 300 + k*74; pts = []
            for i in range(60):
                yy = 400 - i*3.4; xx = x + 26*math.sin(i/9 + t*6.28 + k)
                pts.append((xx, yy))
            d.line(pts, fill=hx(ACCENT)+(200,), width=9, joint="curve")
        d.ellipse([190, 400, 560, 620], fill=(255,255,255,34), outline=hx(ACCENT), width=6)
        d.polygon([(545, 460), (660, 400), (560, 540)], fill=hx(ACCENT2)+(220,))
        d.arc([110, 430, 250, 580], 90, 270, fill=hx(ACCENT2), width=14)
        d.ellipse([340, 372, 410, 412], fill=hx(ACCENT))
        d.line([(170, 632), (580, 632)], fill=(255,255,255,120), width=6)
        d.text((92, 652), "sencha 75 C  -  60 s  -  3 infusions", font=font(23, True), fill=hx(ACCENT))
    else:
        cols = [(56,189,248), (251,191,36), (244,114,182), (167,139,250), (190,24,60)]
        labs = ["SPARK", "WHITE", "ROSE", "RED", "RED+"]
        for i in range(5):
            x = 128 + i*122; hot = i == 3
            lift = int(26*math.sin(t*6.28)) if hot else 0
            d.ellipse([x-44, 300-lift, x+44, 470-lift], outline=(255,255,255,190), width=5)
            d.pieslice([x-38, 300-lift, x+38, 470-lift], 20, 160, fill=cols[i]+(225,))
            d.line([(x, 470-lift), (x, 580-lift)], fill=(255,255,255,190), width=6)
            d.line([(x-36, 584-lift), (x+36, 584-lift)], fill=(255,255,255,190), width=6)
            d.text((x-34, 606), labs[i], font=font(19, True), fill=hx(ACCENT) if hot else (220,232,245))
        d.text((92, 652), "best match 94/100  -  serve 16-18 C", font=font(23, True), fill=hx(ACCENT))
    for i, (lab, val) in enumerate(CARDS):
        y = 180 + i*132
        d.rounded_rectangle([732, y, 1152, y+112], 28, fill=(255,255,255,18), outline=(255,255,255,45))
        d.text((762, y+18), lab, font=font(19, True), fill=hx(ACCENT))
        d.text((762, y+48), val, font=font(36, True), fill=(255,255,255))
    d.rounded_rectangle([732, 576, 1152, 690], 28, fill=hx(ACCENT)+(230,))
    d.text((762, 606), "127.0.0.1 - offline", font=font(26, True), fill=(10,14,22))
    d.text((762, 642), "EN / PT / ES", font=font(22, True), fill=(10,14,22))
    return img
def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i/11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True, append_images=frames[1:], duration=140, loop=0)
    print("assets ok")
if __name__ == "__main__":
    main()
