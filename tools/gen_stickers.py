# Genera los stickers propios de cupcraft (textos meme, explosiones de cómic,
# flechas y marcas, bocadillos), estáticos (PNG) y animados (GIF).
# Uso: python -I gen_stickers.py <carpeta_fuentes> <carpeta_salida> <manifest.json>
# <carpeta_fuentes> debe tener Anton-Regular.ttf y Bangers-Regular.ttf
# (Google Fonts, licencia SIL OFL 1.1).
# El manifest lo lee build_stickers.py para añadirlos al catálogo.
import json, math, os, shutil, subprocess, sys, tempfile
from PIL import Image, ImageDraw, ImageFilter, ImageFont

FONTS, OUT, MANIFEST = sys.argv[1], sys.argv[2], sys.argv[3]
os.makedirs(OUT, exist_ok=True)
ANTON = os.path.join(FONTS, "Anton-Regular.ttf")
BANGERS = os.path.join(FONTS, "Bangers-Regular.ttf")
SS = 3            # supermuestreo para bordes suaves
MAX_STILL = 256   # lado mayor de los PNG
MAX_ANIM = 176    # lado mayor de los GIF

BLACK, WHITE = (17, 17, 17, 255), (255, 255, 255, 255)
RED, YELLOW, GREEN, BLUE = (255, 45, 45, 255), (255, 212, 0, 255), (46, 204, 64, 255), (30, 144, 255, 255)
PINK, PURPLE, ORANGE, CYAN = (255, 64, 160, 255), (160, 80, 255, 255), (255, 140, 0, 255), (0, 220, 255, 255)

manifest = []


def slug(s):
    t = s.lower()
    if t[:1] in "+-":
        t = ("plus " if t[0] == "+" else "minus ") + t[1:]
    for a, b in zip("áéíóúñü¿¡", "aeiounu__"):
        t = t.replace(a, b)
    return "_".join("".join(c if c.isalnum() else " " for c in t).split())


def add(fid, cat, name, en, tags, animated, file):
    manifest.append({"id": fid, "cat": cat, "name": name, "en": en, "tags": tags, "animated": animated, "file": file})


def crop(img, pad=6):
    box = img.getchannel("A").point(lambda v: 255 if v > 8 else 0).getbbox()
    if not box:
        return img
    x0, y0, x1, y1 = box
    return img.crop((max(0, x0 - pad), max(0, y0 - pad), min(img.width, x1 + pad), min(img.height, y1 + pad)))


def fit(img, side):
    s = side / max(img.size)
    return img.resize((max(1, round(img.width * s)), max(1, round(img.height * s))), Image.LANCZOS)


def save_png(img, fid):
    img = fit(crop(img, 6 * SS), MAX_STILL)
    img.quantize(256, method=Image.FASTOCTREE).save(os.path.join(OUT, fid + ".png"), optimize=True)
    return fid + ".png"


def save_gif(frames, fid, fps=12):
    # Recorte común a todos los fotogramas para que no "salte".
    boxes = [f.getchannel("A").point(lambda v: 255 if v > 8 else 0).getbbox() for f in frames]
    boxes = [b for b in boxes if b]
    p = 4 * SS
    box = (max(0, min(b[0] for b in boxes) - p), max(0, min(b[1] for b in boxes) - p),
           min(frames[0].width, max(b[2] for b in boxes) + p), min(frames[0].height, max(b[3] for b in boxes) + p))
    frames = [fit(f.crop(box), MAX_ANIM) for f in frames]
    tmp = tempfile.mkdtemp()
    try:
        for i, f in enumerate(frames):
            f.save(os.path.join(tmp, f"f{i:03d}.png"))
        out = os.path.join(OUT, fid + ".gif")
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-framerate", str(fps), "-i", os.path.join(tmp, "f%03d.png"),
                        "-filter_complex", "[0:v]split[a][b];[a]palettegen=reserve_transparent=1:stats_mode=full[p];[b][p]paletteuse=dither=none:alpha_threshold=128",
                        "-loop", "0", out], check=True)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    return fid + ".gif"


def layered(mask, fill, outline=BLACK, ow=10, shadow=True):
    """Compone forma rellena + contorno + sombra a partir de una máscara (L)."""
    W, H = mask.size
    r = ow * SS
    grown = mask.filter(ImageFilter.GaussianBlur(r * 0.6)).point(lambda v: 255 if v > 6 else 0)
    grown = grown.filter(ImageFilter.GaussianBlur(1.2 * SS))
    out = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    if shadow:
        sh = Image.new("RGBA", (W, H), (0, 0, 0, 0))
        sh.paste((0, 0, 0, 110), (0, 0), grown.filter(ImageFilter.GaussianBlur(3 * SS)))
        out.alpha_composite(sh, (int(3 * SS), int(5 * SS)))
    ol = Image.new("RGBA", (W, H), outline)
    ol.putalpha(grown)
    out.alpha_composite(ol)
    fl = Image.new("RGBA", (W, H), fill)
    fl.putalpha(mask)
    out.alpha_composite(fl)
    return out


# ---------------------------------------------------------------- textos

def wrap(text, max_chars=11):
    words = text.split()
    if len(text) <= max_chars or len(words) == 1:
        return text
    best, cut = None, 1
    for i in range(1, len(words)):
        a, b = " ".join(words[:i]), " ".join(words[i:])
        d = abs(len(a) - len(b))
        if best is None or d < best:
            best, cut = d, i
    return " ".join(words[:cut]) + "\n" + " ".join(words[cut:])


def text_mask(text, font_path, size, spacing=0.08):
    font = ImageFont.truetype(font_path, size * SS)
    t = wrap(text)
    tmp = ImageDraw.Draw(Image.new("L", (1, 1)))
    box = tmp.multiline_textbbox((0, 0), t, font=font, align="center", spacing=int(size * SS * spacing))
    w, h = math.ceil(box[2] - box[0]), math.ceil(box[3] - box[1])
    pad = 40 * SS
    m = Image.new("L", (w + 2 * pad, h + 2 * pad), 0)
    ImageDraw.Draw(m).multiline_text((pad - box[0], pad - box[1]), t, font=font, fill=255, align="center",
                                     spacing=int(size * SS * spacing))
    return m


def text_sticker(text, style, color=None, angle=0):
    if style == "meme":     # blanco con borde negro (el clásico)
        img = layered(text_mask(text, ANTON, 96), WHITE, BLACK, 9)
    elif style == "color":  # relleno de color con borde negro
        img = layered(text_mask(text, ANTON, 96), color, BLACK, 9)
    elif style == "tag":    # etiqueta: texto blanco sobre píldora de color
        m = text_mask(text, ANTON, 80)
        box = m.getbbox()
        W, H = m.size
        pill = Image.new("L", (W, H), 0)
        px, py = 26 * SS, 16 * SS
        ImageDraw.Draw(pill).rounded_rectangle((box[0] - px, box[1] - py, box[2] + px, box[3] + py), radius=22 * SS, fill=255)
        img = layered(pill, color, WHITE, 6)
        t = Image.new("RGBA", (W, H), WHITE)
        t.putalpha(m)
        img.alpha_composite(t)
    elif style == "neon":   # texto claro con brillo de color
        m = text_mask(text, ANTON, 92)
        W, H = m.size
        img = Image.new("RGBA", (W, H), (0, 0, 0, 0))
        for r, a in ((18, 200), (8, 230)):
            g = Image.new("RGBA", (W, H), color[:3] + (255,))
            g.putalpha(m.filter(ImageFilter.GaussianBlur(r * SS)).point(lambda v, a=a: min(255, v * 3) * a // 255))
            img.alpha_composite(g)
        core = layered(m, (255, 255, 255, 255), color, 3, shadow=False)
        img.alpha_composite(core)
    elif style == "comic":  # explosión de cómic con texto
        m = text_mask(text, BANGERS, 92)
        box = m.getbbox()
        W, H = m.size
        cx, cy = (box[0] + box[2]) / 2, (box[1] + box[3]) / 2
        rx, ry = (box[2] - box[0]) * 0.78 + 30 * SS, (box[3] - box[1]) * 0.95 + 30 * SS
        S = int(max(rx, ry) * 2.3)
        canvas = Image.new("L", (max(W, S), max(H, S)), 0)
        ox, oy = (canvas.width - W) // 2, (canvas.height - H) // 2
        canvas.paste(m, (ox, oy))
        cx, cy = cx + ox, cy + oy
        burst = Image.new("L", canvas.size, 0)
        pts, n = [], 18
        for i in range(n * 2):
            a = math.pi * i / n
            k = 1.0 if i % 2 == 0 else 0.68 + 0.08 * math.sin(i * 1.7)
            pts.append((cx + math.cos(a) * rx * k * 1.12, cy + math.sin(a) * ry * k * 1.12))
        ImageDraw.Draw(burst).polygon(pts, fill=255)
        img = layered(burst, color or YELLOW, BLACK, 8)
        t = layered(canvas, RED if color != RED else YELLOW, BLACK, 7, shadow=False)
        img.alpha_composite(t)
    else:
        raise ValueError(style)
    if angle:
        img = img.rotate(angle, resample=Image.BICUBIC, expand=True)
    return img


MEME_WORDS = ["BRUH", "POV", "NPC", "SUS", "LOL", "XD", "GG", "F", "W", "L", "OOF", "YEET", "RIP", "RIZZ",
              "SHEESH", "FACTS", "MOOD", "REAL", "NOOB", "PRO", "GOAT", "CRINGE", "BASED", "NO WAY", "EPIC FAIL",
              "SKILL ISSUE", "LET HIM COOK", "PLOT TWIST", "WAIT FOR IT", "CAUGHT IN 4K", "EMOTIONAL DAMAGE",
              "MAIN CHARACTER", "IT'S OVER", "WE'RE SO BACK", "+1000 AURA", "-1000 AURA", "TO BE CONTINUED...",
              "MEANWHILE...", "5 MINUTES LATER", "THE END", "JAJAJA", "¿QUÉ?", "NOOO", "ÉPICO", "MOMENTO ÉPICO",
              "¿EN SERIO?", "MIENTRAS TANTO...", "5 MINUTOS DESPUÉS", "CONTINUARÁ...", "FIN", "ESPERA...",
              "OK", "SÍ", "NO", "OMG"]
COLOR_WORDS = [("WOW", YELLOW), ("HYPE", ORANGE), ("TOP 1", YELLOW), ("LEVEL UP", GREEN), ("GAME OVER", RED),
               ("VICTORY", YELLOW), ("WINNER", YELLOW), ("NEW RECORD", CYAN), ("¡GOL!", GREEN), ("BRUTAL", RED),
               ("INCREÍBLE", PINK), ("QUÉ CRACK", YELLOW), ("NICE", GREEN), ("LET'S GO", ORANGE), ("VAMOS", ORANGE),
               ("PERFECT", CYAN), ("PERFECTO", CYAN), ("OMG", PINK), ("LOL", YELLOW), ("XD", CYAN)]
TAG_WORDS = [("SUBSCRIBE", RED), ("SUSCRÍBETE", RED), ("LIKE", BLUE), ("DALE LIKE", BLUE), ("FOLLOW", PINK),
             ("SÍGUEME", PINK), ("SHARE", GREEN), ("COMPARTE", GREEN), ("NEW", RED), ("NUEVO", RED),
             ("LIVE", RED), ("EN DIRECTO", RED), ("HOT", ORANGE), ("SALE", RED), ("OFERTA", ORANGE),
             ("VIRAL", PURPLE), ("TRENDING", PURPLE), ("BREAKING NEWS", RED), ("ÚLTIMA HORA", RED),
             ("PART 2", BLUE), ("PARTE 2", BLUE), ("TOP 10", PURPLE), ("TUTORIAL", BLUE), ("SPOILER", BLACK)]
NEON_WORDS = [("VIBES", PINK), ("COOL", CYAN), ("LOVE", PINK), ("PARTY", PURPLE), ("CHILL", CYAN),
              ("GAMER", GREEN), ("NIGHT", PURPLE), ("FIESTA", ORANGE), ("AMOR", PINK), ("OPEN", GREEN)]
COMIC_WORDS = [("BOOM", YELLOW), ("POW", YELLOW), ("BAM", CYAN), ("ZAP", YELLOW), ("KAPOW", ORANGE),
               ("BANG", YELLOW), ("CRASH", CYAN), ("WHAM", YELLOW), ("ZOOM", GREEN), ("SPLASH", CYAN),
               ("WOW", PINK), ("OUCH", YELLOW), ("PUM", YELLOW), ("ZAS", ORANGE), ("CRACK", CYAN)]

COLOR_NAMES = {YELLOW: ("amarillo", "yellow"), ORANGE: ("naranja", "orange"), GREEN: ("verde", "green"),
               RED: ("rojo", "red"), CYAN: ("cian", "cyan"), PINK: ("rosa", "pink"), BLUE: ("azul", "blue"),
               PURPLE: ("morado", "purple"), BLACK: ("negro", "black"), WHITE: ("blanco", "white")}
FEM = {"amarillo": "amarilla", "rojo": "roja", "morado": "morada", "negro": "negra", "blanco": "blanca"}


def gen_texts():
    for w in MEME_WORDS:
        fid = "g_meme_" + slug(w)
        add(fid, "memes", w, w, "meme text texto " + w.lower(), False, save_png(text_sticker(w, "meme"), fid))
    for w, c in COLOR_WORDS:
        fid = "g_txt_" + slug(w) + "_" + COLOR_NAMES[c][1]
        add(fid, "textos", w, w, "text texto " + w.lower() + " " + " ".join(COLOR_NAMES[c]), False,
            save_png(text_sticker(w, "color", c, angle=-6), fid))
    for w, c in TAG_WORDS:
        fid = "g_tag_" + slug(w)
        add(fid, "textos", w, w, "tag etiqueta label text texto youtube " + w.lower(), False,
            save_png(text_sticker(w, "tag", c), fid))
    for w, c in NEON_WORDS:
        fid = "g_neon_" + slug(w)
        add(fid, "textos", w, w, "neon text texto glow " + w.lower(), False, save_png(text_sticker(w, "neon", c), fid))
    for w, c in COMIC_WORDS:
        fid = "g_comic_" + slug(w) + ("_" + COLOR_NAMES[c][1] if w == "WOW" else "")
        add(fid, "textos", w, w, "comic cómic explosion explosión onomatopeya text texto " + w.lower(), False,
            save_png(text_sticker(w, "comic", c, angle=-8), fid))


def anim_text(text, style, color, kind, n=12):
    base = text_sticker(text, style, color)
    W, H = base.size
    S = int(max(W, H) * 1.35)
    frames = []
    for i in range(n):
        t = i / n
        canvas = Image.new("RGBA", (S, S), (0, 0, 0, 0))
        img, dx, dy = base, 0, 0
        if kind == "pulse":
            k = 1.0 + 0.12 * math.sin(2 * math.pi * t)
            img = base.resize((int(W * k), int(H * k)), Image.LANCZOS)
        elif kind == "shake":
            dx, dy = int(math.sin(t * 2 * math.pi * 3) * W * 0.03), int(math.cos(t * 2 * math.pi * 2) * H * 0.04)
            img = base.rotate(math.sin(t * 2 * math.pi * 3) * 5, resample=Image.BICUBIC, expand=True)
        elif kind == "bounce":
            dy = -int(abs(math.sin(math.pi * t)) * H * 0.22)
        elif kind == "pop":
            k = min(1.0, 0.2 + t * 2.4) if t < 0.4 else 1.0 + 0.06 * math.sin((t - 0.4) * 2 * math.pi * 1.6)
            img = base.resize((max(1, int(W * k)), max(1, int(H * k))), Image.LANCZOS)
        elif kind == "blink":
            if i % 6 >= 4:
                img = None
        if img is not None:
            canvas.alpha_composite(img, ((S - img.width) // 2 + dx, (S - img.height) // 2 + dy))
        frames.append(canvas)
    return frames


ANIM_TEXTS = [("WOW", "color", YELLOW, "pulse", "textos"), ("BOOM", "comic", YELLOW, "shake", "textos"),
              ("SUBSCRIBE", "tag", RED, "pulse", "textos"), ("SUSCRÍBETE", "tag", RED, "pulse", "textos"),
              ("LIKE", "tag", BLUE, "bounce", "textos"), ("OMG", "meme", None, "shake", "memes"),
              ("BRUH", "meme", None, "pop", "memes"), ("LOL", "color", YELLOW, "bounce", "textos"),
              ("GG", "meme", None, "pulse", "memes"), ("NO WAY", "meme", None, "shake", "memes"),
              ("JAJAJA", "meme", None, "bounce", "memes"), ("EN DIRECTO", "tag", RED, "blink", "textos"),
              ("LIVE", "tag", RED, "blink", "textos"), ("GAME OVER", "color", RED, "pop", "textos"),
              ("POW", "comic", YELLOW, "pop", "textos"), ("HYPE", "neon", PINK, "pulse", "textos")]


def gen_anim_texts():
    for w, style, c, kind, cat in ANIM_TEXTS:
        fid = "g_anim_" + slug(w) + "_" + kind
        add(fid, cat, w, w, "animated animado text texto " + w.lower(), True, save_gif(anim_text(w, style, c, kind), fid))


# ---------------------------------------------------------------- flechas y marcas

def stroke_mask(size, pts, width):
    m = Image.new("L", size, 0)
    d = ImageDraw.Draw(m)
    d.line(pts, fill=255, width=int(width), joint="curve")
    r = width / 2
    for x, y in (pts[0], pts[-1]):
        d.ellipse((x - r, y - r, x + r, y + r), fill=255)
    return m


def bezier(p0, p1, p2, n=60, upto=1.0):
    out = []
    for i in range(n + 1):
        t = upto * i / n
        out.append(((1 - t) ** 2 * p0[0] + 2 * (1 - t) * t * p1[0] + t * t * p2[0],
                    (1 - t) ** 2 * p0[1] + 2 * (1 - t) * t * p1[1] + t * t * p2[1]))
    return out


def head(d, tip, ang, L, Wd):
    bx, by = tip[0] - math.cos(ang) * L, tip[1] - math.sin(ang) * L
    nx, ny = -math.sin(ang), math.cos(ang)
    d.polygon([tip, (bx + nx * Wd, by + ny * Wd), (bx - nx * Wd, by - ny * Wd)], fill=255)


def straight_arrow_mask(double=False):
    S = 300 * SS
    W = 460 * SS if double else S
    m = Image.new("L", (W, S), 0)
    d = ImageDraw.Draw(m)
    y, h = S / 2, 34 * SS
    x0, x1 = 50 * SS, W - 50 * SS
    hl = 95 * SS
    d.rectangle((x0 + (hl if double else 0) - 2, y - h, x1 - hl + 2, y + h), fill=255)
    head(d, (x1, y), 0, hl, 82 * SS)
    if double:
        head(d, (x0, y), math.pi, hl, 82 * SS)
    return m


def curved_arrow_mask(flip=False, upto=1.0):
    S = 300 * SS
    m = Image.new("L", (S, S), 0)
    p0, p1, p2 = (60 * SS, 230 * SS), (70 * SS, 60 * SS), (235 * SS, 80 * SS)
    pts = bezier(p0, p1, p2, 80, upto)
    w = 30 * SS
    m = stroke_mask((S, S), pts, w)
    if upto >= 0.999:
        a = math.atan2(pts[-1][1] - pts[-4][1], pts[-1][0] - pts[-4][0])
        tip = (pts[-1][0] + math.cos(a) * 40 * SS, pts[-1][1] + math.sin(a) * 40 * SS)
        head(ImageDraw.Draw(m), tip, a, 80 * SS, 62 * SS)
    if flip:
        m = m.transpose(Image.FLIP_LEFT_RIGHT)
    return m


def circle_mask(k=1.0):
    S = 340 * SS
    m = Image.new("L", (S, S), 0)
    cx, cy = S / 2, S / 2
    pts = []
    for i in range(121):
        a = math.radians(-60 + i * 3.15)
        r = (1 + 0.05 * math.sin(a * 2.3) + i * 0.0006) * k
        pts.append((cx + math.cos(a) * 140 * SS * r, cy + math.sin(a) * 95 * SS * r))
    return stroke_mask((S, S), pts, 16 * SS)


def x_mask():
    S = 300 * SS
    m = stroke_mask((S, S), [(60 * SS, 60 * SS), (240 * SS, 240 * SS)], 34 * SS)
    m2 = stroke_mask((S, S), [(240 * SS, 65 * SS), (55 * SS, 235 * SS)], 34 * SS)
    return Image.composite(Image.new("L", (S, S), 255), m, m2)


def check_mask():
    S = 300 * SS
    return stroke_mask((S, S), [(50 * SS, 160 * SS), (120 * SS, 230 * SS), (255 * SS, 70 * SS)], 36 * SS)


def underline_mask():
    W, H = 420 * SS, 120 * SS
    pts = [(30 * SS + i * 3.6 * SS, 60 * SS + math.sin(i / 8) * 14 * SS) for i in range(101)]
    return stroke_mask((W, H), pts, 16 * SS)


def scribble_mask():
    S = 300 * SS
    pts = []
    for i in range(200):
        t = i / 199
        pts.append((60 * SS + t * 180 * SS + math.sin(t * 40) * 30 * SS, 150 * SS + math.cos(t * 40) * 70 * SS))
    return stroke_mask((S, S), pts, 14 * SS)


DIRS = [("derecha", "right", 0), ("abajo derecha", "down right", 45), ("abajo", "down", 90),
        ("abajo izquierda", "down left", 135), ("izquierda", "left", 180), ("arriba izquierda", "up left", 225),
        ("arriba", "up", 270), ("arriba derecha", "up right", 315)]
ARROW_COLORS = [RED, YELLOW, WHITE, GREEN, BLUE, BLACK, PINK, ORANGE]


def colored(mask, color):
    return layered(mask, color, WHITE if color == BLACK else BLACK, 9)


def gen_marks():
    base = straight_arrow_mask()
    for color in ARROW_COLORS:
        es_c, en_c = COLOR_NAMES[color]
        dirs = DIRS if color in (RED, YELLOW, WHITE) else [DIRS[0], DIRS[2], DIRS[4], DIRS[6]]
        for es, en, deg in dirs:
            fid = f"g_arrow_{en_c}_{slug(en)}"
            img = colored(base.rotate(-deg, resample=Image.BICUBIC), color)
            add(fid, "flechas", f"Flecha {FEM.get(es_c, es_c)} {es}", f"{en_c.capitalize()} arrow {en}",
                f"arrow flecha {en} {es} {en_c} {es_c}", False, save_png(img, fid))
    for color in (RED, YELLOW, WHITE, BLACK):
        es_c, en_c = COLOR_NAMES[color]
        for flip, es, en in ((False, "derecha", "right"), (True, "izquierda", "left")):
            fid = f"g_curved_{en_c}_{en}"
            add(fid, "flechas", f"Flecha curva {FEM.get(es_c, es_c)} {es}", f"{en_c.capitalize()} curved arrow {en}",
                f"curved arrow flecha curva dibujada {en_c} {es_c}", False, save_png(colored(curved_arrow_mask(flip), color), fid))
        fid = f"g_double_{en_c}"
        add(fid, "flechas", f"Flecha doble {FEM.get(es_c, es_c)}", f"{en_c.capitalize()} double arrow",
            f"double arrow flecha doble {en_c} {es_c}", False, save_png(colored(straight_arrow_mask(True), color), fid))
    for color in (RED, YELLOW, WHITE, GREEN):
        es_c, en_c = COLOR_NAMES[color]
        fid = f"g_circle_{en_c}"
        add(fid, "flechas", f"Círculo {es_c}", f"{en_c.capitalize()} circle", f"circle círculo rodear marcar highlight {en_c} {es_c}",
            False, save_png(colored(circle_mask(), color), fid))
    marks = [("g_mark_x_red", "Tachar (X roja)", "Red X", "x cross tachar error mal", x_mask(), RED),
             ("g_mark_check_green", "Visto verde", "Green check", "check tick correcto bien", check_mask(), GREEN),
             ("g_mark_underline_red", "Subrayado rojo", "Red underline", "underline subrayar", underline_mask(), RED),
             ("g_mark_underline_yellow", "Subrayado amarillo", "Yellow underline", "underline subrayar", underline_mask(), YELLOW),
             ("g_mark_scribble_red", "Garabato rojo", "Red scribble", "scribble garabato tachar", scribble_mask(), RED),
             ("g_mark_x_white", "Tachar (X blanca)", "White X", "x cross tachar", x_mask(), WHITE)]
    for fid, es, en, tags, m, color in marks:
        add(fid, "flechas", es, en, tags, False, save_png(colored(m, color), fid))

    # Animados
    n = 12
    for es, en, deg in (DIRS[0], DIRS[2], DIRS[4], DIRS[6]):
        frames = []
        for i in range(n):
            off = math.sin(2 * math.pi * i / n) * 22 * SS
            S = base.width
            m = Image.new("L", (S + 60 * SS, S + 60 * SS), 0)
            m.paste(base, (30 * SS + int(off), 30 * SS))
            frames.append(colored(m.rotate(-deg, resample=Image.BICUBIC), RED))
        fid = f"g_anim_arrow_{slug(en)}"
        add(fid, "flechas", f"Flecha {es} (animada)", f"Bouncing arrow {en}", f"animated animada arrow flecha {en} {es}", True,
            save_gif(frames, fid))
    frames = [colored(circle_mask(0.92 + 0.08 * (1 + math.sin(2 * math.pi * i / n)) / 2), RED) for i in range(n)]
    add("g_anim_circle_red", "flechas", "Círculo rojo (animado)", "Pulsing red circle", "animated animado circle círculo rodear",
        True, save_gif(frames, "g_anim_circle_red"))
    frames = [colored(curved_arrow_mask(False, min(1.0, (i + 1) / 10)), RED) for i in range(16)]
    add("g_anim_curved_red", "flechas", "Flecha curva (se dibuja)", "Drawing curved arrow", "animated animada arrow flecha curva",
        True, save_gif(frames, "g_anim_curved_red"))
    frames = []
    for i in range(n):
        k = 1.0 + 0.15 * math.sin(2 * math.pi * i / n)
        S = 300 * SS
        m = Image.new("L", (S, S), 0)
        sm = x_mask().resize((int(S * k * 0.8), int(S * k * 0.8)), Image.LANCZOS)
        m.paste(sm, ((S - sm.width) // 2, (S - sm.height) // 2))
        frames.append(colored(m, RED))
    add("g_anim_x_red", "flechas", "X roja (animada)", "Pulsing red X", "animated animada x error mal tachar", True,
        save_gif(frames, "g_anim_x_red"))


# ---------------------------------------------------------------- bocadillos

def bubble_mask(kind, flip=False):
    W, H = 420 * SS, 340 * SS
    m = Image.new("L", (W, H), 0)
    d = ImageDraw.Draw(m)
    body = (30 * SS, 20 * SS, 390 * SS, 250 * SS)
    tail = [(110 * SS, 220 * SS), (180 * SS, 230 * SS), (70 * SS, 320 * SS)]
    if kind == "round":
        d.ellipse(body, fill=255)
        d.polygon(tail, fill=255)
    elif kind == "box":
        d.rounded_rectangle(body, radius=40 * SS, fill=255)
        d.polygon(tail, fill=255)
    elif kind == "thought":
        cx, cy = 210 * SS, 135 * SS
        for i in range(11):
            a = 2 * math.pi * i / 11
            x, y = cx + math.cos(a) * 140 * SS, cy + math.sin(a) * 82 * SS
            d.ellipse((x - 55 * SS, y - 55 * SS, x + 55 * SS, y + 55 * SS), fill=255)
        d.ellipse((cx - 150 * SS, cy - 90 * SS, cx + 150 * SS, cy + 90 * SS), fill=255)
        for x, y, r in ((95 * SS, 262 * SS, 22 * SS), (62 * SS, 305 * SS, 13 * SS)):
            d.ellipse((x - r, y - r, x + r, y + r), fill=255)
    elif kind == "shout":
        cx, cy, pts, n = 210 * SS, 135 * SS, [], 16
        for i in range(n * 2):
            a = math.pi * i / n
            k = 1.0 if i % 2 == 0 else 0.78
            pts.append((cx + math.cos(a) * 185 * SS * k, cy + math.sin(a) * 120 * SS * k))
        d.polygon(pts, fill=255)
        d.polygon([(120 * SS, 200 * SS), (180 * SS, 215 * SS), (60 * SS, 325 * SS)], fill=255)
    if flip:
        m = m.transpose(Image.FLIP_LEFT_RIGHT)
    return m


def bubble(kind, text=None, flip=False, fill=WHITE, ink=BLACK):
    img = layered(bubble_mask(kind, flip), fill, BLACK, 7)
    if text:
        font = ImageFont.truetype(BANGERS, 80 * SS)
        d = ImageDraw.Draw(img)
        cy = 135 * SS
        size = 80 * SS
        while True:
            font = ImageFont.truetype(BANGERS, size)
            b = d.textbbox((0, 0), text, font=font)
            if b[2] - b[0] <= 270 * SS or size < 30 * SS:
                break
            size -= 4 * SS
        d.text((210 * SS - (b[0] + b[2]) / 2, cy - (b[1] + b[3]) / 2), text, font=font, fill=ink)
    return img


def gen_bubbles():
    kinds = [("round", "Bocadillo", "Speech bubble"), ("box", "Bocadillo cuadrado", "Box speech bubble"),
             ("thought", "Pensamiento", "Thought bubble"), ("shout", "Grito", "Shout bubble")]
    for kind, es, en in kinds:
        for flip, es_s, en_s in ((False, "izquierda", "left"), (True, "derecha", "right")):
            fid = f"g_bubble_{kind}_{en_s}"
            add(fid, "bocadillos", f"{es} ({es_s})", f"{en} ({en_s})", f"bubble bocadillo globo speech {kind} {es.lower()}",
                False, save_png(bubble(kind, flip=flip), fid))
    for kind, fill, es_c in (("round", YELLOW, "amarillo"), ("shout", YELLOW, "amarillo"), ("round", PINK, "rosa"),
                             ("box", CYAN, "cian"), ("thought", (220, 220, 255, 255), "lila")):
        en_c = {"amarillo": "yellow", "rosa": "pink", "cian": "cyan", "lila": "lilac"}[es_c]
        fid = f"g_bubble_{kind}_{en_c}"
        base_es = {"round": "Bocadillo", "box": "Bocadillo cuadrado", "thought": "Pensamiento", "shout": "Grito"}[kind]
        add(fid, "bocadillos", f"{base_es} {es_c}", f"{en_c.capitalize()} {kind} bubble", f"bubble bocadillo {es_c} {en_c}",
            False, save_png(bubble(kind, fill=fill), fid))
    texts = [("round", "¡HOLA!", "Hello"), ("round", "¿QUÉ?", "What?"), ("shout", "¡¡NOOO!!", "Noooo!"),
             ("round", "JAJAJA", "Hahaha"), ("thought", "HMM...", "Hmm..."), ("round", "...", "..."),
             ("shout", "!!!", "!!!"), ("thought", "???", "???"), ("round", "OMG", "OMG"), ("round", "BRUH", "Bruh"),
             ("box", "¡GRACIAS!", "Thanks!"), ("box", "TE QUIERO", "Love you"), ("round", "OK", "OK"),
             ("shout", "¡WOW!", "Wow!"), ("round", "LOL", "LOL"), ("box", "HELLO!", "Hello!"),
             ("round", "¿EN SERIO?", "Seriously?"), ("shout", "¡AYUDA!", "Help!"), ("thought", "ZZZ...", "Zzz..."),
             ("round", "NO", "No"), ("round", "SÍ", "Yes"), ("box", "¡BIENVENIDOS!", "Welcome!")]
    for i, (kind, t, en) in enumerate(texts):
        fid = f"g_bubble_txt_{slug(t) or 'dots'}_{i}"
        add(fid, "bocadillos", t, en.upper() if en.isalpha() and len(en) <= 4 else en,
            f"bubble bocadillo {t.lower()} {en.lower()}", False, save_png(bubble(kind, t, flip=i % 2 == 1), fid))

    # Animados: «escribiendo...» y bocadillos que aparecen.
    frames = []
    W, H = 300 * SS, 170 * SS
    m = Image.new("L", (W, H), 0)
    ImageDraw.Draw(m).rounded_rectangle((20 * SS, 20 * SS, 280 * SS, 150 * SS), radius=65 * SS, fill=255)
    base = layered(m, (235, 235, 240, 255), (60, 60, 70, 255), 3)
    for i in range(15):
        img = base.copy()
        d = ImageDraw.Draw(img)
        for k in range(3):
            ph = (i / 15 - k * 0.18) % 1.0
            dy = -math.sin(ph * math.pi * 2) * 14 * SS if ph < 0.5 else 0
            x, y, r = (95 + k * 55) * SS, 85 * SS + dy, 17 * SS
            d.ellipse((x - r, y - r, x + r, y + r), fill=(110, 110, 125, 255))
        frames.append(img)
    add("g_anim_typing", "bocadillos", "Escribiendo...", "Typing...", "animated animado typing escribiendo chat dots puntos",
        True, save_gif(frames, "g_anim_typing"))
    for kind, t, en in (("shout", "!!!", "!!!"), ("round", "¡HOLA!", "Hello!"), ("round", "?", "?")):
        b = bubble(kind, t)
        frames = []
        for i in range(14):
            tt = i / 14
            k = min(1.0, 0.15 + tt * 3) if tt < 0.3 else 1.0 + 0.05 * math.sin((tt - 0.3) * 2 * math.pi * 1.4)
            c = Image.new("RGBA", (int(b.width * 1.1), int(b.height * 1.1)), (0, 0, 0, 0))
            r = b.resize((max(1, int(b.width * k)), max(1, int(b.height * k))), Image.LANCZOS)
            c.alpha_composite(r, ((c.width - r.width) // 2, (c.height - r.height) // 2))
            frames.append(c)
        fid = f"g_anim_bubble_{kind}_{slug(t) or 'q'}"
        add(fid, "bocadillos", f"{t} (animado)", f"{en} (animated)", f"animated animado bubble bocadillo {t.lower()}", True,
            save_gif(frames, fid))


gen_texts()
gen_anim_texts()
gen_marks()
gen_bubbles()
ids = [e["id"] for e in manifest]
assert len(ids) == len(set(ids)), [i for i in ids if ids.count(i) > 1]
json.dump(manifest, open(MANIFEST, "w", encoding="utf8"), ensure_ascii=False, indent=0)
print(len(manifest), "stickers propios,", sum(e["animated"] for e in manifest), "animados")
