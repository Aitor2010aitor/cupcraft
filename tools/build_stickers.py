# Descarga y prepara los stickers incluidos en cupcraft.
#  - Estáticos: Microsoft Fluent Emoji 3D (MIT)  -> PNG 192px cuantizado
#  - Animados : Google Noto Emoji Animation (CC BY 4.0) -> GIF 160px 12 fps
#  - Propios  : textos, flechas y bocadillos de tools/gen_stickers.py
#  - Packs    : OpenMoji (CC BY-SA 4.0), Kenney Emotes y Tiny RPG Emoji (CC0) de tools/extra_stickers.py
# Uso: python -I build_stickers.py <carpeta_descargas> <crate cupcraft-app>
# <carpeta_descargas> debe contener:
#   tree.json            API de árbol de GitHub de microsoft/fluentui-emoji (recursive=1)
#   fluent_meta.json     {carpeta: metadata.json} de cada emoji de Fluent
#   noto_api.json        https://googlefonts.github.io/noto-emoji-animation/data/api.json
#   emoji-test.txt       https://unicode.org/Public/emoji/latest/emoji-test.txt (subgrupos)
#   cldr_es_annotations.json / cldr_es_annotationsDerived.json  (nombres en español, CLDR)
#   gen_manifest.json    salida de gen_stickers.py (generado en assets/stickers)
#   extra_manifest.json  salida de extra_stickers.py (OpenMoji, Kenney, Tiny RPG), opcional
import json, os, subprocess, sys, urllib.parse, urllib.request
from concurrent.futures import ThreadPoolExecutor
from PIL import Image

DL, CRATE = sys.argv[1], sys.argv[2]
OUT = os.path.join(CRATE, "assets", "stickers")
RAW = os.path.join(DL, "raw")
os.makedirs(OUT, exist_ok=True); os.makedirs(RAW, exist_ok=True)

# (id categoría, nombre visible)
CATS = [
    ("memes", "Memes"), ("caras", "Caras"), ("gestos", "Gestos"), ("personajes", "Personajes"), ("amor", "Amor"),
    ("animales", "Animales"), ("naturaleza", "Naturaleza y clima"), ("comida", "Comida"), ("fiesta", "Fiesta"),
    ("deportes", "Deportes y juegos"), ("musica", "Música y cine"), ("viajes", "Viajes y lugares"),
    ("objetos", "Objetos"), ("textos", "Textos"), ("bocadillos", "Bocadillos"), ("pixel", "Pixel art"), ("flechas", "Flechas y marcas"),
    ("simbolos", "Señales"),
]

# Animados (nombre, codepoint de Noto)
ANIM = {
    "caras": [("Risa", "1f602"), ("Muerto de risa", "1f923"), ("Enamorado", "1f60d"), ("Alucinado", "1f929"),
              ("Fiesta", "1f973"), ("Llorando", "1f62d"), ("Grito", "1f631"), ("Pensando", "1f914"),
              ("Mente explota", "1f92f"), ("Por favor", "1f97a"), ("Guiño", "1f609"), ("Ojos en blanco", "1f644"),
              ("Enfadado", "1f621"), ("Calavera", "1f480"), ("Fantasma", "1f47b"), ("Derritiéndose", "1fae0"),
              ("Besito", "1f618"), ("Corazones", "1f970"), ("Gafas de sol", "1f60e"), ("Dormido", "1f634")],
    "gestos": [("Me gusta", "1f44d"), ("Aplausos", "1f44f"), ("Hola", "1f44b"), ("Gracias", "1f64f"),
               ("Músculo", "1f4aa"), ("Celebrar", "1f64c"), ("Ojos", "1f440")],
    "amor": [("Corazón", "2764_fe0f"), ("Corazón roto", "1f494"), ("Corazón brillante", "1f496"),
             ("Corazón en llamas", "2764_fe0f_200d_1f525"), ("Beso", "1f48b")],
    "animales": [("Mariposa", "1f98b"), ("Unicornio", "1f984"), ("Pingüino", "1f427"), ("Dragón", "1f409"), ("Panda", "1f43c"), ("Zorro", "1f98a")],
    "comida": [("Pizza", "1f355"), ("Palomitas", "1f37f"), ("Tarta", "1f382")],
    "fiesta": [("Confeti", "1f389"), ("Destellos", "2728"), ("Fuego", "1f525"), ("100", "1f4af"),
               ("Cohete", "1f680"), ("Explosión", "1f4a5"), ("Trofeo", "1f3c6"), ("Dinero volando", "1f4b8")],
    "musica": [("Notas", "1f3b6")],
    "naturaleza": [("Arcoíris", "1f308"), ("Rayo", "26a1"), ("Copo de nieve", "2744_fe0f"), ("Planeta", "1f30d")],
    "simbolos": [("Correcto", "2705"), ("Error", "274c"), ("Exclamación", "2757"), ("Pregunta", "2753"),
                 ("Sirena", "1f6a8"), ("Bombilla", "1f4a1")],
}

# Estáticos 3D (nombre, carpeta de fluentui-emoji)
STATIC = {
    "caras": [("Sonrisa", "Grinning face"), ("Risa", "Face with tears of joy"), ("Enamorado", "Smiling face with heart-eyes"),
              ("Alucinado", "Star-struck"), ("Gafas de sol", "Smiling face with sunglasses"), ("Fiesta", "Partying face"),
              ("Llorando", "Loudly crying face"), ("Grito", "Face screaming in fear"), ("Pensando", "Thinking face"),
              ("Mente explota", "Exploding head"), ("Por favor", "Pleading face"), ("Empollón", "Nerd face"),
              ("Loco", "Zany face"), ("Silencio", "Shushing face"), ("Ojos en blanco", "Face with rolling eyes"),
              ("Pícaro", "Smirking face"), ("Al revés", "Upside-down face"), ("Enfadado", "Angry face"),
              ("Calavera", "Skull"), ("Fantasma", "Ghost"), ("Alien", "Alien"), ("Robot", "Robot"),
              ("Caca", "Pile of poo"), ("Payaso", "Clown face"), ("Vaquero", "Cowboy hat face"),
              ("Monóculo", "Face with monocle"), ("Calor", "Hot face"), ("Frío", "Cold face"),
              ("Dinero", "Money-mouth face"), ("Derritiéndose", "Melting face"), ("Saludo", "Saluting face"),
              ("Aguantando lágrimas", "Face holding back tears"), ("Diablillo", "Smiling face with horns"),
              ("Ángel", "Smiling face with halo"), ("Mareado", "Face with spiral eyes"), ("Gato riendo", "Cat with tears of joy")],
    "gestos": [("Me gusta", "Thumbs up"), ("No me gusta", "Thumbs down"), ("Aplausos", "Clapping hands"),
               ("Hola", "Waving hand"), ("OK", "OK hand"), ("Victoria", "Victory hand"), ("Gracias", "Folded hands"),
               ("Músculo", "Flexed biceps"), ("Celebrar", "Raising hands"), ("Corazón con manos", "Heart hands"),
               ("Llámame", "Call me hand"), ("Dedos cruzados", "Crossed fingers"), ("Señalar arriba", "Index pointing up"),
               ("Señalar derecha", "Backhand index pointing right"), ("Puño", "Oncoming fist"), ("Rock", "Sign of the horns"),
               ("Ojos", "Eyes"), ("Cerebro", "Brain"), ("Mono no veo", "See-no-evil monkey"), ("Mono no hablo", "Speak-no-evil monkey")],
    "amor": [("Corazón rojo", "Red heart"), ("Corazón naranja", "Orange heart"), ("Corazón amarillo", "Yellow heart"),
             ("Corazón verde", "Green heart"), ("Corazón azul", "Blue heart"), ("Corazón morado", "Purple heart"),
             ("Corazón negro", "Black heart"), ("Corazón blanco", "White heart"), ("Corazón rosa", "Pink heart"),
             ("Corazón roto", "Broken heart"), ("Corazón brillante", "Sparkling heart"), ("Dos corazones", "Two hearts"),
             ("Corazón flechado", "Heart with arrow"), ("Corazón con lazo", "Heart with ribbon"),
             ("Corazón en llamas", "Heart on fire"), ("Beso", "Kiss mark"), ("Carta de amor", "Love letter"),
             ("Rosa", "Rose"), ("Anillo", "Ring")],
    "animales": [("Perro", "Dog face"), ("Gato", "Cat face"), ("Zorro", "Fox"), ("Panda", "Panda"),
                 ("Unicornio", "Unicorn"), ("León", "Lion"), ("Rana", "Frog"), ("Pingüino", "Penguin"),
                 ("Búho", "Owl"), ("Mariposa", "Butterfly"), ("Dragón", "Dragon"), ("T-Rex", "T-rex"),
                 ("Tiburón", "Shark"), ("Pulpo", "Octopus"), ("Tortuga", "Turtle"), ("Abeja", "Honeybee"),
                 ("Delfín", "Dolphin"), ("Conejo", "Rabbit face"), ("Oso", "Bear"), ("Pollito", "Baby chick")],
    "comida": [("Pizza", "Pizza"), ("Hamburguesa", "Hamburger"), ("Patatas fritas", "French fries"), ("Taco", "Taco"),
               ("Sushi", "Sushi"), ("Dónut", "Doughnut"), ("Tarta", "Birthday cake"), ("Helado", "Soft ice cream"),
               ("Palomitas", "Popcorn"), ("Café", "Hot beverage"), ("Té de burbujas", "Bubble tea"),
               ("Fresa", "Strawberry"), ("Sandía", "Watermelon"), ("Aguacate", "Avocado"), ("Galleta", "Cookie"),
               ("Cupcake", "Cupcake"), ("Piruleta", "Lollipop"), ("Chocolate", "Chocolate bar")],
    "fiesta": [("Confeti", "Party popper"), ("Bola de confeti", "Confetti ball"), ("Globo", "Balloon"),
               ("Regalo", "Wrapped gift"), ("Trofeo", "Trophy"), ("Medalla de oro", "1st place medal"),
               ("Destellos", "Sparkles"), ("Fuegos artificiales", "Fireworks"), ("Corona", "Crown"),
               ("Diamante", "Gem stone"), ("Estrella brillante", "Glowing star"), ("Fuego", "Fire"),
               ("Explosión", "Collision"), ("100", "Hundred points"), ("Bolsa de dinero", "Money bag"),
               ("Cohete", "Rocket"), ("Mareo", "Dizzy"), ("Bola de discoteca", "Mirror ball")],
    "musica": [("Nota", "Musical note"), ("Notas", "Musical notes"), ("Micrófono", "Microphone"),
               ("Auriculares", "Headphone"), ("Guitarra", "Guitar"), ("Claqueta", "Clapper board"),
               ("Cámara de fotos", "Camera with flash"), ("Cámara de vídeo", "Video camera"),
               ("Cámara de cine", "Movie camera"), ("Televisión", "Television"), ("Mando", "Video game"),
               ("Dado", "Game die"), ("Altavoz", "Speaker high volume"), ("Radio", "Radio")],
    "naturaleza": [("Sol", "Sun"), ("Arcoíris", "Rainbow"), ("Luna", "Crescent moon"), ("Estrella", "Star"),
                   ("Tormenta", "Cloud with lightning and rain"), ("Copo de nieve", "Snowflake"), ("Gota", "Droplet"),
                   ("Tornado", "Tornado"), ("Flor de cerezo", "Cherry blossom"), ("Girasol", "Sunflower"),
                   ("Trébol", "Four leaf clover"), ("Palmera", "Palm tree"), ("Cactus", "Cactus"),
                   ("Hoja de arce", "Maple leaf"), ("Saturno", "Ringed planet"), ("Planeta Tierra", "Globe showing europe-africa"),
                   ("Volcán", "Volcano"), ("Rayo", "High voltage"), ("Ola", "Water wave"), ("Nube", "Cloud")],
    "simbolos": [("Correcto", "Check mark button"), ("Error", "Cross mark"), ("Exclamación", "Red exclamation mark"),
                 ("Pregunta", "Red question mark"), ("Atención", "Warning"), ("Prohibido", "Prohibited"),
                 ("Bocadillo", "Speech balloon"), ("Pensamiento", "Thought balloon"), ("Nuevo", "New button"),
                 ("Cool", "Cool button"), ("SOS", "Sos button"), ("Gratis", "Free button"), ("Arriba", "Up arrow"),
                 ("Derecha", "Right arrow"), ("Sirena", "Police car light"), ("Campana", "Bell"),
                 ("Megáfono", "Megaphone"), ("Bombilla", "Light bulb"), ("Lupa", "Magnifying glass tilted left"),
                 ("Chincheta", "Round pushpin"), ("Reloj de arena", "Hourglass done"), ("Despertador", "Alarm clock")],
    "objetos": [("Móvil", "Mobile phone"), ("Portátil", "Laptop"), ("Dinero con alas", "Money with wings"),
                ("Billete", "Dollar banknote"), ("Llave", "Key"), ("Bomba", "Bomb"), ("Varita mágica", "Magic wand"),
                ("Bola de cristal", "Crystal ball"), ("Libros", "Books"), ("Lápiz", "Pencil"),
                ("Birrete", "Graduation cap"), ("Pintalabios", "Lipstick"), ("Gafas de sol", "Sunglasses"),
                ("Bolsas de compras", "Shopping bags"), ("Avión", "Airplane"), ("Coche", "Automobile"),
                ("Candado", "Locked"), ("Paleta de pintor", "Artist palette"), ("Imán", "Magnet"), ("Paraguas", "Umbrella")],
}


# Las flechas van a su categoría.
STATIC["flechas"] = [x for x in STATIC["simbolos"] if x[1] in ("Up arrow", "Right arrow")]
STATIC["simbolos"] = [x for x in STATIC["simbolos"] if x[1] not in ("Up arrow", "Right arrow")]

# Memes: atajos a emojis muy usados en memes (mismo archivo, otra categoría).
MEME_STATIC = ["Moai", "Skull", "Clown face", "Nerd face", "Eyes", "Melting face", "Face with monocle",
               "Face with raised eyebrow", "Smirking face", "Rolling on the floor laughing", "Face with tears of joy",
               "Exploding head", "Pleading face", "Face holding back tears", "Saluting face", "Dotted line face",
               "Shaking face", "Neutral face", "Expressionless face", "Grimacing face", "Unamused face", "Woozy face",
               "Yawning face", "Face with hand over mouth", "Face with open eyes and hand over mouth",
               "Face with peeking eye", "Zipper-mouth face", "Lying face", "Hot face", "Cold face", "Disguised face",
               "Face exhaling", "Face with diagonal mouth", "Upside-down face", "Zany face", "Cowboy hat face",
               "Crying cat", "Weary cat", "Skull and crossbones", "Pile of poo", "Ghost", "Alien", "Robot", "Ogre",
               "Goblin", "Troll", "Ninja", "Person facepalming", "Person shrugging", "Speaking head", "Brain",
               "Billed cap", "Goat", "Triangular flag", "Chart increasing", "Chart decreasing", "Fire",
               "Hundred points", "Popcorn", "Crown", "Gem stone", "Money bag", "Rocket", "Trophy"]
MEME_ANIM = ["1f480", "1f921", "1f913", "1f9d0", "1f928", "1f440", "1fae0", "1f62c", "1f644", "1f60f",
             "1f92f", "1f5ff", "1f410", "1f92b", "1f925", "1fae1", "1f979", "1f972", "1f624", "1f47d"]

# Animados extra de Noto por popularidad (cupo por categoría).
ANIM_QUOTA = {"caras": 16, "gestos": 6, "personajes": 2, "amor": 4, "animales": 9, "naturaleza": 5, "comida": 5,
              "fiesta": 5, "deportes": 3, "musica": 2, "viajes": 3, "objetos": 3, "simbolos": 4}

SKIP_NAMES = {"Middle finger", "Cigarette"}


def get(url, path):
    if not os.path.exists(path):
        req = urllib.request.Request(url, headers={"User-Agent": "sticker-fetch"})
        with urllib.request.urlopen(req, timeout=60) as r:
            data = r.read()
        with open(path + ".part", "wb") as f:
            f.write(data)
        os.replace(path + ".part", path)
    return path


def slug(s):
    return "".join(c if c.isalnum() else "_" for c in s.lower()).strip("_")


def key(seq):
    """Clave de secuencia: codepoints en minúscula sin FE0F."""
    parts = seq.replace("_", " ").replace("-", " ").lower().split()
    return " ".join(p.lstrip("0") or "0" for p in parts if p != "fe0f")


def chars(k):
    return "".join(chr(int(p, 16)) for p in k.split())


def J(name):
    return json.load(open(os.path.join(DL, name), encoding="utf8"))


# --- subgrupos de Unicode (emoji-test.txt) y orden oficial
SUB, ORDER = {}, {}
group = sub = None
for line in open(os.path.join(DL, "emoji-test.txt"), encoding="utf8"):
    if line.startswith("# group:"):
        group = line.split(":", 1)[1].strip()
    elif line.startswith("# subgroup:"):
        sub = line.split(":", 1)[1].strip()
    elif line.strip() and not line.startswith("#") and ";" in line:
        k = key(line.split(";")[0])
        if k not in SUB:
            SUB[k] = (group, sub)
            ORDER[k] = len(ORDER)

# --- nombres en español (CLDR)
ES = {}
for f, root in (("cldr_es_annotations.json", "annotations"), ("cldr_es_annotationsDerived.json", "annotationsDerived")):
    for g, v in J(f)[root]["annotations"].items():
        if "tts" in v:
            ES.setdefault(g.replace("\ufe0f", ""), v["tts"][0])


def es_name(k, fallback):
    n = ES.get(chars(k).replace("\ufe0f", ""))
    return (n[0].upper() + n[1:]) if n else fallback


LIGHT_OBJ = ("candle", "flashlight", "bulb", "lamp", "lantern", "magnifying")
KEEP_GEOM = {"Red circle", "Hollow red circle", "Red triangle", "Red triangle pointed down"}


def cat_for(name, k):
    g, s = SUB.get(k, (None, None))
    low = name.lower()
    if name in SKIP_NAMES:
        return None
    if g == "Smileys & Emotion":
        if s == "heart" or name == "Kiss mark":
            return "amor"
        return "simbolos" if s == "emotion" else "caras"
    if g == "People & Body":
        if (low.startswith("man ") or low.startswith("woman ")) and "dancing" not in low:
            return None
        if s and (s.startswith("hand") or s == "body-parts"):
            return "gestos"
        return "deportes" if s == "person-sport" else "personajes"
    if g == "Animals & Nature":
        return "naturaleza" if s and s.startswith("plant") else "animales"
    if g == "Food & Drink":
        return "comida"
    if g == "Travel & Places":
        if s == "sky & weather":
            return "naturaleza"
        if s == "time":
            return None if ("oclock" in low or "thirty" in low) else "objetos"
        return "viajes"
    if g == "Activities":
        if s in ("event", "award-medal"):
            return "fiesta"
        if s in ("sport", "game"):
            return "deportes"
        return "musica" if name == "Performing arts" else "objetos"
    if g == "Objects":
        if s in ("music", "musical-instrument"):
            return "musica"
        if s == "light & video":
            return "objetos" if any(w in low for w in LIGHT_OBJ) else "musica"
        return "objetos"
    if g == "Symbols":
        if s == "arrow":
            return "flechas"
        if s in ("zodiac", "keycap", "religion"):
            return None
        if s == "alphanum" and (low.startswith("japanese") or low.startswith("input") or "blood type" in low
                                or name in ("Circled m", "P button", "Copyright", "Registered", "Trade mark")):
            return None
        if s == "geometric" and name not in KEEP_GEOM:
            return None
        return "simbolos"
    if g == "Flags":
        return "simbolos"
    return None


# --- fuentes
tree = J("tree.json")["tree"]
pngs = [x["path"] for x in tree if x["path"].lower().endswith(".png") and "/3D/" in x["path"]]
meta = J("fluent_meta.json")
noto = {x["codepoint"]: x for x in J("noto_api.json")["icons"]}
gen = J("gen_manifest.json") + (J("extra_manifest.json") if os.path.exists(os.path.join(DL, "extra_manifest.json")) else [])


def fluent_src(folder):
    pre = f"assets/{folder}/".lower()
    cand = [p for p in pngs if p.lower().startswith(pre)]
    cand = [p for p in cand if "/default/" in p.lower()] or cand
    return cand[0] if cand else None


def fkey(folder):
    m = meta.get(folder)
    return key(m["unicode"]) if m and m.get("unicode") else ""


# --- plan de estáticos: curados + automáticos
used = set()
static_plan = {c: [] for c, _ in CATS}   # cat -> [(name, folder)]
for cat, items in STATIC.items():
    for name, folder in items:
        static_plan[cat].append((name, folder)); used.add(folder.lower())
auto = []
for folder, m in meta.items():
    if folder.lower() in used or not m:
        continue
    k = fkey(folder)
    cat = cat_for(folder, k)
    if cat:
        auto.append((ORDER.get(k, 10 ** 6), cat, es_name(k, folder), folder))
for _, cat, name, folder in sorted(auto):
    static_plan[cat].append((name, folder))
curated_es = {folder: name for items in STATIC.values() for name, folder in items}
meme_static = [(curated_es.get(f) or es_name(fkey(f), f), f) for f in MEME_STATIC if f in meta]

# --- plan de animados: curados + extra por popularidad
anim_plan = {c: list(ANIM.get(c, [])) for c, _ in CATS}
have = {cp for items in ANIM.values() for _, cp in items}
quota = dict(ANIM_QUOTA)
for ic in sorted(noto.values(), key=lambda x: -x.get("popularity", 0)):
    cp = ic["codepoint"]
    k = key(cp)
    if cp in have or any(t in k.split() for t in ("1f3fb", "1f3fc", "1f3fd", "1f3fe", "1f3ff")):
        continue
    en = ic["tags"][0].strip(":").replace("-", " ") if ic.get("tags") else cp
    cat = cat_for(en.capitalize(), k)
    if cat and quota.get(cat, 0) > 0:
        quota[cat] -= 1
        anim_plan[cat].append((es_name(k, en.capitalize()), cp)); have.add(cp)
anim_names = {cp: n for items in anim_plan.values() for n, cp in items}
meme_anim = [(anim_names.get(cp) or es_name(key(cp), cp), cp) for cp in MEME_ANIM if cp in noto]

# --- descargas en paralelo
jobs = []
for items in list(static_plan.values()) + [meme_static]:
    for _, folder in items:
        src = fluent_src(folder)
        if src:
            jobs.append(("https://raw.githubusercontent.com/microsoft/fluentui-emoji/main/" + urllib.parse.quote(src),
                         os.path.join(RAW, "fl_" + slug(folder) + ".png")))
for items in list(anim_plan.values()) + [meme_anim]:
    for _, cp in items:
        if cp in noto:
            jobs.append((f"https://fonts.gstatic.com/s/e/notoemoji/latest/{cp}/512.gif", os.path.join(RAW, f"noto_{cp}.gif")))
jobs = list({p: u for u, p in jobs}.items())
fails = []


def dl(job):
    path, url = job
    try:
        get(url, path)
    except Exception as e:
        fails.append((url, str(e)))


with ThreadPoolExecutor(16) as ex:
    list(ex.map(dl, jobs))
print("descargas:", len(jobs), "fallos:", len(fails), fails[:5])


# --- conversión
def make_anim(cp):
    fid = f"a_{cp}"
    out = os.path.join(OUT, fid + ".gif")
    raw = os.path.join(RAW, f"noto_{cp}.gif")
    if not os.path.exists(raw):
        return None
    if not os.path.exists(out):
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", raw, "-filter_complex",
                        "[0:v]fps=12,scale=160:160:flags=lanczos,split[a][b];[a]palettegen=reserve_transparent=1:stats_mode=full[p];[b][p]paletteuse=dither=none:alpha_threshold=128",
                        out], check=True)
    return fid


def make_static(folder):
    fid = "s_" + slug(folder)
    out = os.path.join(OUT, fid + ".png")
    raw = os.path.join(RAW, "fl_" + slug(folder) + ".png")
    if not os.path.exists(raw):
        return None
    if not os.path.exists(out):
        im = Image.open(raw).convert("RGBA").resize((192, 192), Image.LANCZOS)
        im.quantize(256, method=Image.FASTOCTREE).save(out, optimize=True)
    return fid


anim_cps = sorted({cp for items in list(anim_plan.values()) + [meme_anim] for _, cp in items if cp in noto})
static_folders = sorted({f for items in list(static_plan.values()) + [meme_static] for _, f in items})
with ThreadPoolExecutor(8) as ex:
    anim_ok = dict(zip(anim_cps, ex.map(make_anim, anim_cps)))
    static_ok = dict(zip(static_folders, ex.map(make_static, static_folders)))


def noto_meta(cp, name):
    tags = " ".join(noto[cp].get("tags", [])).replace(":", "").replace("-", " ")
    en = noto[cp]["tags"][0].strip(":").replace("-", " ").capitalize() if noto[cp].get("tags") else name
    return en, tags


def fl_tags(folder):
    m = meta.get(folder) or {}
    return " ".join([folder.lower()] + [w.lower() for w in m.get("keywords", []) if w.lower() != folder.lower()])


# entrada: (id, cat, name, en, tags, animated, alias, file)
entries, missing = [], []
for cat, _ in CATS:
    # animados
    for name, cp in anim_plan[cat]:
        fid = anim_ok.get(cp)
        if not fid:
            missing.append(("anim", cp)); continue
        en, tags = noto_meta(cp, name)
        entries.append((fid, cat, name, en, tags + " " + name.lower(), True, False, fid + ".gif"))
    if cat == "memes":
        for name, cp in meme_anim:
            fid = anim_ok.get(cp)
            if fid:
                en, tags = noto_meta(cp, name)
                entries.append(("m_" + fid, cat, name, en, tags + " " + name.lower() + " meme", True, True, fid + ".gif"))
    for g in gen:
        if g["cat"] == cat and g["animated"]:
            entries.append((g["id"], cat, g["name"], g["en"], g["tags"], True, False, g["file"]))
    # estáticos
    curated = len(STATIC.get(cat, []))
    for name, folder in static_plan[cat][:curated]:
        fid = static_ok.get(folder)
        if not fid:
            missing.append(("static", folder)); continue
        entries.append((fid, cat, name, folder, fl_tags(folder) + " " + name.lower(), False, False, fid + ".png"))
    for g in gen:
        if g["cat"] == cat and not g["animated"]:
            entries.append((g["id"], cat, g["name"], g["en"], g["tags"], False, False, g["file"]))
    if cat == "memes":
        for name, folder in meme_static:
            fid = static_ok.get(folder)
            if fid:
                entries.append(("m_" + fid, cat, name, folder, fl_tags(folder) + " " + name.lower() + " meme", False, True, fid + ".png"))
    for name, folder in static_plan[cat][curated:]:
        fid = static_ok.get(folder)
        if not fid:
            missing.append(("static", folder)); continue
        entries.append((fid, cat, name, folder, fl_tags(folder) + " " + name.lower(), False, False, fid + ".png"))

print("FALTAN:", missing)
ids = [e[0] for e in entries]
assert len(ids) == len(set(ids)), sorted({i for i in ids if ids.count(i) > 1})
for e in entries:
    assert os.path.exists(os.path.join(OUT, e[7])), e

# Quita de la carpeta lo que ya no está en el catálogo.
keep = {e[7] for e in entries} | {"LICENSES.md"}
for f in os.listdir(OUT):
    if f not in keep:
        os.remove(os.path.join(OUT, f))


def rs(s):
    return json.dumps(s, ensure_ascii=False)


lines = [
    "//! Catálogo de stickers incluidos (generado por tools/build_stickers.py; no editar a mano).",
    "//! Estáticos: Microsoft Fluent Emoji 3D (MIT). Animados: Google Noto Emoji Animation (CC BY 4.0).",
    "//! Textos, flechas y bocadillos: propios (tools/gen_stickers.py, fuentes Anton y Bangers, SIL OFL).",
    "//! Packs: OpenMoji (CC BY-SA 4.0), Kenney Emotes Pack y Tiny RPG Emoji Pack I (CC0) (tools/extra_stickers.py).",
    "",
    "pub struct StickerAsset {",
    "    pub id: &'static str,",
    "    pub cat: &'static str,",
    "    pub name: &'static str,",
    "    /// Nombre en inglés (resto de idiomas).",
    "    pub en: &'static str,",
    "    /// Palabras clave para la búsqueda (en minúsculas).",
    "    pub tags: &'static str,",
    "    pub animated: bool,",
    "    /// Copia de otro sticker en una segunda categoría (p. ej. «Memes»): no se",
    "    /// repite en «Animados» ni en la búsqueda.",
    "    pub alias: bool,",
    "    pub bytes: &'static [u8],",
    "}",
    "",
    "/// (id, nombre visible) de cada categoría, en orden.",
    "pub const STICKER_CATS: &[(&str, &str)] = &[",
] + [f"    ({rs(c)}, {rs(n)})," for c, n in CATS] + ["];", "", "pub static STICKERS: &[StickerAsset] = &["]
for fid, cat, name, en, tags, anim, alias, file in entries:
    lines.append(f"    StickerAsset {{ id: {rs(fid)}, cat: {rs(cat)}, name: {rs(name)}, en: {rs(en)}, tags: {rs(tags.lower())}, "
                 f"animated: {str(anim).lower()}, alias: {str(alias).lower()}, bytes: include_bytes!(\"../assets/stickers/{file}\") }},")
lines.append("];")
open(os.path.join(CRATE, "src", "sticker_data.rs"), "w", encoding="utf8", newline="\n").write("\n".join(lines) + "\n")
total = sum(os.path.getsize(os.path.join(OUT, f)) for f in keep if f != "LICENSES.md")
real = [e for e in entries if not e[6]]
print(len(real), "stickers (+", len(entries) - len(real), "atajos en Memes),", sum(e[5] for e in real), "animados,",
      round(total / 1e6, 2), "MB")
import collections
print(collections.Counter(e[1] for e in entries))
