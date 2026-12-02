# Stickers de packs libres descargados de internet:
#  - OpenMoji 17 «extras» (CC BY-SA 4.0)  https://openmoji.org  -> PNG 160px
#  - Kenney Emotes Pack (CC0)              https://kenney.nl     -> PNG pixel art x4
#  - Tiny RPG Emoji Pack I (CC0, tiopalada) opengameart.org      -> GIF animado x4
# Uso: python -I extra_stickers.py <descargas> <salida = crate/assets/stickers> <manifest.json>
# <descargas> debe tener:
#   om/color618.zip   openmoji-618x618-color.zip (release 17.0.0)
#   om/openmoji.json  data/openmoji.json del mismo tag
#   kenney/x/         kenney_emotesPack.zip descomprimido
#   tiny/x/           emojipacki.zip descomprimido
# Escribe <manifest.json> con el mismo formato que gen_stickers.py; build_stickers.py lo
# añade al catálogo. Se dejan fuera logos de marcas y personas reales.
import io
import json
import os
import sys
import zipfile

from PIL import Image

DL, OUT, MAN = sys.argv[1], sys.argv[2], sys.argv[3]
os.makedirs(OUT, exist_ok=True)
items = []


def add(fid, cat, name, en, tags, animated, file):
    items.append({"id": fid, "cat": cat, "name": name, "en": en, "tags": (tags + " " + name + " " + en).lower(),
                  "animated": animated, "file": file})


def save_png(im, path):
    im.quantize(256, method=Image.FASTOCTREE).save(path, optimize=True)


# --- OpenMoji extras: anotación inglesa -> (categoría, nombre en español)
OM = {
    # animales y naturaleza
    "goldfish": ("animales", "Pez dorado"), "donkey": ("animales", "Burro"), "doe": ("animales", "Cierva"),
    "spouting-orca": ("animales", "Orca soplando"), "narwhal": ("animales", "Narval"), "beluga": ("animales", "Beluga"),
    "porpoise": ("animales", "Marsopa"), "pigeon": ("animales", "Paloma"), "macaw": ("animales", "Guacamayo"),
    "microbe": ("animales", "Microbio"), "hacker cat": ("memes", "Gato hacker"),
    "poppy": ("naturaleza", "Amapola"), "iceberg": ("naturaleza", "Iceberg"), "floating ice": ("naturaleza", "Hielo flotante"),
    "floating ice broken": ("naturaleza", "Hielo roto"), "ice shelf": ("naturaleza", "Plataforma de hielo"),
    "ice shelf melting": ("naturaleza", "Hielo derritiéndose"), "oil spill": ("naturaleza", "Vertido de petróleo"),
    "exhaust gases factory": ("naturaleza", "Fábrica contaminando"), "solar energy": ("naturaleza", "Energía solar"),
    "exhaust gases car": ("naturaleza", "Humo de coche"), "sea level rise": ("naturaleza", "Subida del mar"),
    "wind energy": ("naturaleza", "Energía eólica"), "reusable bag": ("naturaleza", "Bolsa reutilizable"),
    "radioactive waste": ("naturaleza", "Residuo radiactivo"), "nuclear power plant": ("naturaleza", "Central nuclear"),
    "atom bomb": ("naturaleza", "Bomba atómica"), "volcano eruption": ("naturaleza", "Erupción volcánica"),
    "volcano ashes": ("naturaleza", "Ceniza volcánica"), "tsunami": ("naturaleza", "Tsunami"),
    "earthquake": ("naturaleza", "Terremoto"), "avalanche": ("naturaleza", "Avalancha"), "flood": ("naturaleza", "Inundación"),
    "wild fire": ("naturaleza", "Incendio forestal"), "foggy mountain": ("naturaleza", "Montaña con niebla"),
    "black hole": ("naturaleza", "Agujero negro"),
    "gardener man": ("personajes", "Jardinero"), "gardener woman": ("personajes", "Jardinera"),
    "gardening gloves": ("objetos", "Guantes de jardín"), "lawn mower": ("objetos", "Cortacésped"),
    "wheelbarrow": ("objetos", "Carretilla"), "spade": ("objetos", "Pala"), "trowel": ("objetos", "Paleta"),
    "axe": ("objetos", "Hacha"), "saw": ("objetos", "Sierra"),
    # caras y personajes
    "exhausted face": ("caras", "Cara agotada"), "incredulous face": ("caras", "Cara incrédula"),
    "dejected face": ("caras", "Cara abatida"), "annoyed face with tongue": ("caras", "Cara molesta con lengua"),
    "drunk person": ("personajes", "Persona borracha"), "person with dog": ("personajes", "Persona con perro"),
    "horse riding": ("deportes", "Equitación"), "barista": ("personajes", "Barista"), "windsurfing": ("deportes", "Windsurf"),
    "horse jumping hurdle": ("deportes", "Salto a caballo"), "dj": ("musica", "DJ"), "dj man": ("musica", "DJ hombre"),
    "dj woman": ("musica", "DJ mujer"), "polar explorer": ("personajes", "Explorador polar"),
    "female doctor": ("personajes", "Doctora"), "male doctor": ("personajes", "Doctor"),
    "female nurse": ("personajes", "Enfermera"), "male nurse": ("personajes", "Enfermero"),
    "person with medical mask": ("personajes", "Persona con mascarilla"), "person sneezing into elbow": ("personajes", "Estornudo en el codo"),
    "nuclear worker man": ("personajes", "Trabajador nuclear"), "guy fawkes mask": ("memes", "Máscara de Guy Fawkes"),
    "stick figure": ("memes", "Monigote"), "stick figure with arms raised": ("memes", "Monigote con brazos arriba"),
    "stick figure leaning left": ("memes", "Monigote inclinado izquierda"), "stick figure leaning right": ("memes", "Monigote inclinado derecha"),
    "stick figure with dress": ("memes", "Monigote con vestido"),
    # gestos de pantalla
    "tap": ("gestos", "Toque"), "double tap": ("gestos", "Doble toque"), "three finger operation": ("gestos", "Tres dedos"),
    "move": ("gestos", "Mover"), "scroll": ("gestos", "Desplazar"), "swipe": ("gestos", "Deslizar"),
    "scroll horizontal": ("gestos", "Desplazar horizontal"), "page move": ("gestos", "Pasar página"),
    "swipe left": ("gestos", "Deslizar a la izquierda"), "swipe up": ("gestos", "Deslizar arriba"),
    "swipe right": ("gestos", "Deslizar a la derecha"), "swipe down": ("gestos", "Deslizar abajo"),
    "finger pushing button": ("gestos", "Dedo pulsando botón"), "ai hand": ("gestos", "Mano IA"),
    "no handshaking": ("gestos", "Sin apretón de manos"), "wash hands": ("gestos", "Lavarse las manos"),
    # comida
    "half orange fruit": ("comida", "Media naranja"), "pretzel": ("comida", "Pretzel"), "pomegranate": ("comida", "Granada"),
    "latte macchiato": ("comida", "Latte macchiato"), "roasted coffee bean": ("comida", "Grano de café"), "cake": ("comida", "Pastel"),
    "champignon brown": ("comida", "Champiñón marrón"), "champignon white": ("comida", "Champiñón blanco"),
    "boule bread": ("comida", "Pan redondo"), "glass bottle": ("comida", "Botella de cristal"), "plastic bottle": ("comida", "Botella de plástico"),
    "espresso machine": ("comida", "Cafetera exprés"), "french press": ("comida", "Cafetera de émbolo"),
    "moka pot": ("comida", "Cafetera italiana"), "milk jug": ("comida", "Jarra de leche"),
    "coffee grinder": ("comida", "Molinillo de café"), "drip coffee maker": ("comida", "Cafetera de goteo"),
    # viajes y lugares
    "cafeteria": ("viajes", "Cafetería"), "stairway": ("viajes", "Escalera"), "town": ("viajes", "Pueblo"),
    "elevator": ("viajes", "Ascensor"), "eiffel tower": ("viajes", "Torre Eiffel"), "parking garage": ("viajes", "Parking"),
    "space shuttle": ("viajes", "Transbordador espacial"), "great pyramid of giza": ("viajes", "Pirámide de Guiza"),
    "colossus of rhodes": ("viajes", "Coloso de Rodas"), "moai": ("memes", "Moái"), "autonomous car": ("viajes", "Coche autónomo"),
    "polar research station": ("viajes", "Base polar"), "shelter": ("viajes", "Refugio"),
    # objetos y tecnología
    "armchair": ("objetos", "Sillón"), "picture": ("objetos", "Cuadro"), "lighter": ("objetos", "Mechero"),
    "outlet": ("objetos", "Enchufe"), "motorbike helmet": ("objetos", "Casco de moto"), "first aid kit": ("objetos", "Botiquín"),
    "wireframes": ("objetos", "Bocetos"), "code editor": ("objetos", "Editor de código"), "switch": ("objetos", "Interruptor"),
    "surveillance": ("objetos", "Cámara de vigilancia"), "augmented reality": ("objetos", "Realidad aumentada"),
    "led": ("objetos", "LED"), "motor": ("objetos", "Motor"), "virtual reality": ("objetos", "Realidad virtual"),
    "cable": ("objetos", "Cable"), "tablet": ("objetos", "Tableta"), "gps": ("objetos", "GPS"), "smartwatch": ("objetos", "Reloj inteligente"),
    "washing machine": ("objetos", "Lavadora"), "keyboard": ("objetos", "Teclado"), "drone": ("objetos", "Dron"),
    "solar cell": ("objetos", "Panel solar"), "circuit": ("objetos", "Circuito"), "qr code": ("objetos", "Código QR"),
    "barcode": ("objetos", "Código de barras"), "pills": ("objetos", "Pastillas"), "plaster": ("objetos", "Tirita"),
    "medication": ("objetos", "Medicamento"), "first aid bag": ("objetos", "Maletín de primeros auxilios"),
    "clinical thermometer": ("objetos", "Termómetro"), "crutches": ("objetos", "Muletas"), "wheel chair": ("objetos", "Silla de ruedas"),
    "brain": ("objetos", "Cerebro"), "headache": ("caras", "Dolor de cabeza"), "backache": ("personajes", "Dolor de espalda"),
    "sanitizer spray": ("objetos", "Desinfectante"), "medical gloves": ("objetos", "Guantes médicos"),
    "geiger counter": ("objetos", "Contador Geiger"), "timer": ("objetos", "Temporizador"), "scales": ("objetos", "Báscula"),
    # botones e interfaz (útiles en vídeos)
    "upload": ("simbolos", "Subir"), "download": ("simbolos", "Descargar"), "share": ("simbolos", "Compartir"),
    "wifi": ("simbolos", "Wifi"), "copy": ("simbolos", "Copiar"), "filter": ("simbolos", "Filtro"), "cursor": ("simbolos", "Cursor"),
    "save": ("simbolos", "Guardar"), "edit": ("simbolos", "Editar"), "home button": ("simbolos", "Inicio"),
    "add button": ("simbolos", "Añadir"), "delete": ("simbolos", "Borrar"), "comment": ("simbolos", "Comentario"),
    "more information": ("simbolos", "Más información"), "hamburger menu": ("simbolos", "Menú"), "close": ("simbolos", "Cerrar"),
    "return": ("simbolos", "Volver"), "forward": ("simbolos", "Adelante"), "chats": ("bocadillos", "Chats"),
    "people dialogue": ("bocadillos", "Conversación"), "interview": ("bocadillos", "Entrevista"),
    "collaboration": ("simbolos", "Colaboración"), "toggle button": ("simbolos", "Interruptor encendido"),
    "location indicator": ("simbolos", "Ubicación"), "location indicator red": ("simbolos", "Ubicación roja"),
    "mobile message": ("simbolos", "Mensaje en el móvil"), "web syndication": ("simbolos", "RSS"),
    "power symbol": ("simbolos", "Botón de encendido"), "power sleep symbol": ("simbolos", "Modo reposo"),
    "warning fire": ("simbolos", "Peligro de fuego"), "warning tsunami": ("simbolos", "Aviso de tsunami"),
    "warning volcano": ("simbolos", "Aviso de volcán"), "emergency exit": ("simbolos", "Salida de emergencia"),
    "sos stencil": ("textos", "SOS"), "ok stencil": ("textos", "OK"), "no stencil": ("textos", "NO"),
    "warning strip": ("simbolos", "Franja de aviso"), "quarantine": ("simbolos", "Cuarentena"),
    "social distancing": ("simbolos", "Distancia social"), "first aid": ("simbolos", "Primeros auxilios"),
    "evacuate": ("simbolos", "Evacuar"), "north": ("flechas", "Norte"), "arrow turn right": ("flechas", "Giro a la derecha"),
    "left right black arrow": ("flechas", "Flecha izquierda-derecha"), "up down black arrow": ("flechas", "Flecha arriba-abajo"),
    "anticlockwise triangle-headed top u-shaped arrow": ("flechas", "Flecha en U"),
    "star with left half black": ("simbolos", "Media estrella"), "black star": ("simbolos", "Estrella negra"),
    # ajedrez
    "white chess king": ("deportes", "Rey blanco"), "white chess queen": ("deportes", "Reina blanca"),
    "white chess rook": ("deportes", "Torre blanca"), "white chess bishop": ("deportes", "Alfil blanco"),
    "white chess knight": ("deportes", "Caballo blanco"), "white chess pawn": ("deportes", "Peón blanco"),
    "black chess king": ("deportes", "Rey negro"), "black chess queen": ("deportes", "Reina negra"),
    "black chess rook": ("deportes", "Torre negra"), "black chess bishop": ("deportes", "Alfil negro"),
    "black chess knight": ("deportes", "Caballo negro"),
    # banderas
    "pride": ("amor", "Bandera del orgullo"), "esperanto flag": ("simbolos", "Bandera del esperanto"),
    "andalusia flag": ("simbolos", "Bandera de Andalucía"), "aragon flag": ("simbolos", "Bandera de Aragón"),
    "asturian flag": ("simbolos", "Bandera de Asturias"), "cantabria flag": ("simbolos", "Bandera de Cantabria"),
    "ceuta flag": ("simbolos", "Bandera de Ceuta"), "castile-la mancha flag": ("simbolos", "Bandera de Castilla-La Mancha"),
    "canary islands flag": ("simbolos", "Bandera de Canarias"), "catalonia flag": ("simbolos", "Bandera de Cataluña"),
    "extremadura flag": ("simbolos", "Bandera de Extremadura"), "galicia flag": ("simbolos", "Bandera de Galicia"),
    "balearic islands flag": ("simbolos", "Bandera de Baleares"), "murcia flag": ("simbolos", "Bandera de Murcia"),
    "madrid autonomous community flag": ("simbolos", "Bandera de Madrid"), "melilla flag": ("simbolos", "Bandera de Melilla"),
    "navarra chartered community": ("simbolos", "Bandera de Navarra"), "basque flag": ("simbolos", "Bandera del País Vasco"),
    "la rioja flag": ("simbolos", "Bandera de La Rioja"), "valencian community flag": ("simbolos", "Bandera de la Comunidad Valenciana"),
    "queretaro flag": ("simbolos", "Bandera de Querétaro"), "yucatan flag": ("simbolos", "Bandera de Yucatán"),
    "california flag": ("simbolos", "Bandera de California"), "texas flag": ("simbolos", "Bandera de Texas"),
    "quebec flag": ("simbolos", "Bandera de Quebec"), "bretagne flag": ("simbolos", "Bandera de Bretaña"),
    "bavaria flag": ("simbolos", "Bandera de Baviera"),
}
om = json.load(open(os.path.join(DL, "om", "openmoji.json"), encoding="utf8"))
z = zipfile.ZipFile(os.path.join(DL, "om", "color618.zip"))
seen = set()
for x in om:
    a = x["annotation"].strip()
    if x["group"].startswith("extras") and a.startswith("castile and le"):
        hit = ("simbolos", "Bandera de Castilla y León")
    elif x["group"] == "extras-unicode" and x["subgroups"] == "regional-indicator":
        letter = chr(0x41 + int(x["hexcode"], 16) - 0x1F1E6)
        hit = ("textos", f"Letra {letter}")
        a = f"letter {letter}"
    else:
        hit = OM.get(a) if x["group"].startswith("extras") else None
    if not hit or a in seen:
        continue
    seen.add(a)
    cat, es = hit
    fid = "o_" + x["hexcode"].lower().replace("-", "_")
    im = Image.open(io.BytesIO(z.read(x["hexcode"] + ".png"))).convert("RGBA")
    bbox = im.getbbox()
    if bbox:
        im = im.crop(bbox)
    im.thumbnail((160, 160), Image.LANCZOS)
    save_png(im, os.path.join(OUT, fid + ".png"))
    add(fid, cat, es, a[:1].upper() + a[1:], "openmoji " + (x.get("tags") or "") + " " + (x.get("openmoji_tags") or ""), False, fid + ".png")
missing = sorted(set(OM) - seen)
print("OpenMoji:", len(seen), "| no encontrados:", missing)

# --- Kenney Emotes (pixel art; estilo 1 con bocadillo y estilo 8 sin fondo)
KEN = {
    "alert": ("Alerta", "Alert"), "anger": ("Enfado", "Anger"), "bars": ("Rayas de susto", "Shock lines"),
    "cash": ("Dinero", "Cash"), "circle": ("Círculo", "Circle"), "cloud": ("Nube", "Cloud"), "cross": ("Cruz", "Cross"),
    "dots1": ("Un punto", "One dot"), "dots2": ("Dos puntos", "Two dots"), "dots3": ("Puntos suspensivos", "Three dots"),
    "drop": ("Gota de sudor", "Sweat drop"), "drops": ("Gotas de sudor", "Sweat drops"), "exclamation": ("Exclamación", "Exclamation"),
    "exclamations": ("Doble exclamación", "Double exclamation"), "faceAngry": ("Cara enfadada", "Angry face"),
    "faceHappy": ("Cara feliz", "Happy face"), "faceSad": ("Cara triste", "Sad face"), "heart": ("Corazón", "Heart"),
    "heartBroken": ("Corazón roto", "Broken heart"), "hearts": ("Corazones", "Hearts"), "idea": ("Idea", "Idea"),
    "laugh": ("Jaja", "Haha"), "music": ("Música", "Music"), "question": ("Pregunta", "Question"), "sleep": ("Sueño", "Sleep"),
    "sleeps": ("Mucho sueño", "Sleepy"), "star": ("Estrella", "Star"), "stars": ("Estrellas", "Stars"), "swirl": ("Mareo", "Dizzy"),
    "_": ("Bocadillo vacío", "Empty bubble"),
}
for style, suffix_es, suffix_en in ((1, "bocadillo pixel", "pixel bubble"), (8, "pixel", "pixel")):
    for key, (es, en) in KEN.items():
        if style == 8 and key in ("_", "dots1", "dots2"):
            continue
        src = os.path.join(DL, "kenney", "x", "PNG", "Pixel", f"Style {style}", f"emote_{key}.png")
        im = Image.open(src).convert("RGBA")
        im = im.crop(im.getbbox())
        im = im.resize((im.width * 5, im.height * 5), Image.NEAREST)
        fid = f"k_{style}_{key.strip('_').lower() or 'empty'}"
        im.save(os.path.join(OUT, fid + ".png"), optimize=True)
        add(fid, "pixel", f"{es} ({suffix_es})", f"{en} ({suffix_en})", "kenney emote pixel retro juego game", False, fid + ".png")

# --- Tiny RPG Emoji Pack I (hojas 5x4 de 32 px -> GIF animado x4)
TINY = {
    "Angry": ("Enfadado", "Angry"), "Cant": ("No puedo", "Can't"), "Come": ("Ven aquí", "Come here"), "Crying": ("Llorando", "Crying"),
    "Cute": ("Monada", "Cute"), "Dizzy": ("Mareado", "Dizzy"), "Down": ("Abajo", "Down"), "Drooling": ("Babeando", "Drooling"),
    "Eager": ("Con ganas", "Eager"), "Exclamation": ("Exclamación", "Exclamation"), "Frustrated": ("Frustrado", "Frustrated"),
    "Headblown": ("Cabeza explotada", "Mind blown"), "Idea": ("Idea", "Idea"), "Kissing": ("Beso", "Kissing"),
    "Laughing": ("Riendo", "Laughing"), "Left": ("Izquierda", "Left"), "Lit": ("En llamas", "Lit"), "Love": ("Amor", "Love"),
    "Neutral": ("Neutral", "Neutral"), "No": ("No", "No"), "Ok": ("OK", "OK"), "OMG": ("OMG", "OMG"), "Question": ("Pregunta", "Question"),
    "Right": ("Derecha", "Right"), "Silence": ("Silencio", "Silence"), "Sleepy": ("Dormido", "Sleepy"),
    "Speechless": ("Sin palabras", "Speechless"), "Sweat": ("Sudando", "Sweat"), "Thinking": ("Pensando", "Thinking"),
    "Tongue": ("Lengua fuera", "Tongue out"), "up": ("Arriba", "Up"), "Yes": ("Sí", "Yes"),
}
SC = 4
for key, (es, en) in TINY.items():
    sheet = Image.open(os.path.join(DL, "tiny", "x", f"20250405emoticons-Sheet{key}.png")).convert("RGBA")
    cols, rows = sheet.width // 32, sheet.height // 32
    frames = []
    for r in range(rows):
        for c in range(cols):
            f = sheet.crop((c * 32, r * 32, c * 32 + 32, r * 32 + 32))
            if f.getbbox():
                frames.append(f.resize((32 * SC, 32 * SC), Image.NEAREST))
    # Fondo transparente en GIF: índice 255 reservado.
    pal = []
    for f in frames:
        p = f.convert("RGB").quantize(255, method=Image.FASTOCTREE, dither=Image.Dither.NONE)
        mask = f.getchannel("A").point(lambda v: 255 if v < 128 else 0)
        p.paste(255, mask=mask)
        pal.append(p)
    fid = "t_" + key.lower()
    durations = [90] * len(pal)
    durations[-1] = 600
    pal[0].save(os.path.join(OUT, fid + ".gif"), save_all=True, append_images=pal[1:], duration=durations, loop=0,
                transparency=255, disposal=2, optimize=False)
    add(fid, "pixel", f"{es} (animado)", f"{en} (animated)", "tiny rpg emoji pixel retro juego game", True, fid + ".gif")

json.dump(items, open(MAN, "w", encoding="utf8"), ensure_ascii=False, indent=0)
print(len(items), "stickers de packs,", sum(i["animated"] for i in items), "animados")
