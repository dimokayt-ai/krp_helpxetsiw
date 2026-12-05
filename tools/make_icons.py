"""Генерация иконок проекта (Pillow). Запуск: python tools/make_icons.py"""

from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
ASSETS.mkdir(exist_ok=True)

S = 64
WHITE = (255, 255, 255, 255)
BOLD = Path("C:/Windows/Fonts/segoeuib.ttf")
REGULAR = Path("C:/Windows/Fonts/segoeui.ttf")


def font(size: int, bold: bool = True):
    path = BOLD if bold and BOLD.exists() else (REGULAR if REGULAR.exists() else None)
    return ImageFont.truetype(str(path), size) if path else ImageFont.load_default()


def canvas():
    return Image.new("RGBA", (S, S), (0, 0, 0, 0)), ImageDraw.Draw(Image.new("RGBA", (S, S), (0, 0, 0, 0)))


def new(draw=False):
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    return img, ImageDraw.Draw(img)


def save(img: Image.Image, name: str):
    img.save(ASSETS / name)
    print("wrote", ASSETS / name)


def centered_letter(letter: str, name: str):
    img, d = new()
    d.rounded_rectangle((6, 6, 58, 58), radius=16, outline=WHITE, width=4)
    d.text((32, 31), letter, font=font(30), fill=WHITE, anchor="mm")
    save(img, name)


# ── Монохромные иконки интерфейса (белые, красятся акцентом в UI) ──
def icon_book():
    img, d = new()
    d.rounded_rectangle((10, 13, 32, 51), radius=4, outline=WHITE, width=4)
    d.rounded_rectangle((32, 13, 54, 51), radius=4, outline=WHITE, width=4)
    d.line((32, 17, 32, 48), fill=WHITE, width=3)
    save(img, "ic_book.png")


def icon_send():
    img, d = new()
    d.polygon([(9, 30), (55, 10), (39, 54), (31, 37)], outline=WHITE)
    d.line((9, 30, 55, 10), fill=WHITE, width=4)
    d.line((55, 10, 31, 37), fill=WHITE, width=4)
    d.line((31, 37, 39, 54), fill=WHITE, width=4)
    d.line((31, 37, 9, 30), fill=WHITE, width=4)
    save(img, "ic_send.png")


def icon_eye():
    img, d = new()
    d.ellipse((7, 19, 57, 45), outline=WHITE, width=4)
    d.ellipse((25, 23, 39, 41), fill=WHITE)
    save(img, "ic_eye.png")


def icon_megaphone():
    img, d = new()
    d.polygon([(10, 25), (30, 15), (30, 49), (10, 39)], outline=WHITE)
    d.line((10, 25, 30, 15), fill=WHITE, width=4)
    d.line((30, 49, 10, 39), fill=WHITE, width=4)
    d.rounded_rectangle((30, 28, 41, 36), radius=3, outline=WHITE, width=3)
    d.line((43, 20, 52, 14), fill=WHITE, width=4)
    d.line((44, 32, 55, 32), fill=WHITE, width=4)
    d.line((43, 44, 52, 50), fill=WHITE, width=4)
    save(img, "ic_megaphone.png")


def icon_drag():
    img, d = new()
    for x in (24, 40):
        for y in (17, 32, 47):
            d.ellipse((x - 3, y - 3, x + 3, y + 3), fill=WHITE)
    save(img, "ic_drag.png")


def icon_check():
    img, d = new()
    d.line((14, 34, 27, 46, 51, 18), fill=WHITE, width=6, joint="curve")
    save(img, "ic_check.png")


# ── Иконки фракций ──
for letter, name in [
    ("Д", "faction_dps.png"), ("П", "faction_pps.png"), ("О", "faction_opg.png"),
    ("Ф", "faction_fsb.png"), ("С", "faction_sk.png"), ("М", "faction_usbm.png"),
    ("Б", "faction_usbf.png"),
]:
    centered_letter(letter, name)

icon_book()
icon_send()
icon_eye()
icon_megaphone()
icon_drag()
icon_check()

# ── Цветная иконка приложения для окна ──
W = 256
img = Image.new("RGBA", (W, W), (0, 0, 0, 0))
d = ImageDraw.Draw(img)
mask = Image.new("L", (W, W), 0)
ImageDraw.Draw(mask).rounded_rectangle((4, 4, W - 4, W - 4), radius=58, fill=255)
grad = Image.new("RGBA", (W, W))
gd = ImageDraw.Draw(grad)
for y in range(W):
    t = y / (W - 1)
    r = int(10 + (94 - 10) * t)
    g = int(132 + (92 - 132) * t)
    b = int(255 + (230 - 255) * t)
    gd.line((0, y, W, y), fill=(r, g, b, 255))
img.paste(grad, (0, 0), mask)
d = ImageDraw.Draw(img)
d.rounded_rectangle((4, 4, W - 4, W - 4), radius=58, outline=(255, 255, 255, 90), width=3)
d.text((W // 2, W // 2 - 8), "K", font=font(150), fill=WHITE, anchor="mm")
d.ellipse((168, 166, 196, 194), fill=(255, 255, 255, 230))
save(img, "app_icon.png")
