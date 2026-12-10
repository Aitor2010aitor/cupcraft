# -*- coding: utf-8 -*-
"""Guion + animaciones de la clase. Cada escena: narración (segs) + dibujo sincronizado con las marcas (cues)."""
import math, cairo
from lib import *

PROF_SPEC = PROF
MAIN = (690, 470)
S_PAS = (800, 205)
S_DORM = (575, 215)
S_DESP = (1165, 470)
LUCIA_POS = (430, 300)
HOUSE_BOX = (X0, Y0, RW * 3, RH * 2)
SRC = "Fuente principal: Xataka Basics · «Qué es una red Mesh, cómo funciona y en qué se diferencian con un repetidor o PLC»"


# ----------------------------------------------------------------- ayudantes
def cover(c, x, y, r, col, a):
    if a <= 0.01:
        return
    c.save()
    c.rectangle(*HOUSE_BOX)
    c.clip()
    g = cairo.RadialGradient(x, y, 0, x, y, r)
    g.add_color_stop_rgba(0, col[0], col[1], col[2], 0.42 * a)
    g.add_color_stop_rgba(0.7, col[0], col[1], col[2], 0.18 * a)
    g.add_color_stop_rgba(1, col[0], col[1], col[2], 0)
    c.set_source(g)
    c.arc(x, y, r, 0, 2 * math.pi)
    c.fill()
    c.restore()


def clip_house(c):
    c.rectangle(*HOUSE_BOX)
    c.clip()


def mlink(c, p1, p2, T, a=1.0, col=PURPLE, n=2, lw=3, speed=0.4):
    if a <= 0.01:
        return
    line(c, p1[0], p1[1], p2[0], p2[1], col, lw, a * 0.7, dash=[8, 7], off=-T * 20)
    flow(c, [p1, p2], T, col, a, n=n, speed=speed, r=4.5)


def tag(c, x, y, s, col=BLUE, a=1.0, size=18):
    return pill(c, x, y, s, col, a, size)


def title_banner(c, s, a=1.0, col=BLUE, y=64):
    w = tw(c, s, 26, True) + 50
    rr(c, 780 - w / 2, y - 24, w, 48, 24, col, a)
    text(c, s, 780, y, 26, WHITE, "c", True, a)


def card(c, x, y, w, h, a=1.0, fill=WHITE, stroke=None, r=18):
    rr(c, x + 3, y + 5, w, h, r, (0, 0, 0), 0.1 * a)
    rr(c, x, y, w, h, r, fill, a, stroke, 2)


def check(c, x, y, r=14, a=1.0, col=GREEN):
    circ(c, x, y, r, col, a)
    line(c, x - r * 0.45, y, x - r * 0.1, y + r * 0.35, WHITE, r * 0.22, a)
    line(c, x - r * 0.1, y + r * 0.35, x + r * 0.5, y - r * 0.35, WHITE, r * 0.22, a)


def cross(c, x, y, r=14, a=1.0, col=RED):
    circ(c, x, y, r, col, a)
    line(c, x - r * 0.4, y - r * 0.4, x + r * 0.4, y + r * 0.4, WHITE, r * 0.22, a)
    line(c, x - r * 0.4, y + r * 0.4, x + r * 0.4, y - r * 0.4, WHITE, r * 0.22, a)


def sat_set(c, T, a=1.0, which=(1, 1, 1), main_glow=False):
    node(c, *MAIN, 1.0, "main", a, T, main_glow)
    if which[0]: node(c, *S_PAS, 1.0, "sat", a, T)
    if which[1]: node(c, *S_DORM, 1.0, "sat", a, T)
    if which[2]: node(c, *S_DESP, 1.0, "sat", a, T)


def lucia(c, T, face="sad", a=1.0, level=0, pos=LUCIA_POS, s=0.5, walk=0.0, flip=False, bad=True):
    person(c, pos[0], pos[1], s, LUCIA, T, 0, hold="phone", face=face, walk=walk, flip=flip, a=a)


def block_bg_floor(c):
    c.rectangle(-200, 622, W + 400, 300)
    setc(c, (0, 0, 0), 0.25)
    c.fill()


# --------------------------------------------------------------- iconos de bloque
def ic_wifi(c, x, y, T):
    wifi_icon(c, x, y + 60, 6.5, 3, WHITE, 1, (0.5, 0.6, 0.8))
    waves(c, x, y + 55, T, (0.6, 0.85, 1), 150, 0.8, n=3, a0=-math.pi * 0.85, a1=-math.pi * 0.15)


def ic_mesh(c, x, y, T):
    pts = [(x - 120, y + 60), (x, y - 70), (x + 120, y + 60), (x, y + 70)]
    for i in range(4):
        for j in range(i + 1, 4):
            line(c, pts[i][0], pts[i][1], pts[j][0], pts[j][1], (0.6, 0.85, 1), 3, 0.6, [8, 6], -T * 20)
    for i, p in enumerate(pts):
        node(c, p[0], p[1], 1.3, "main" if i == 3 else "sat", 1, T)


def ic_flow(c, x, y, T):
    router(c, x - 140, y + 20, 1.3, 1, T)
    node(c, x + 10, y + 10, 1.3, "main", 1, T)
    phone(c, x + 150, y + 10, 1.5)
    arrow(c, x - 80, y + 10, x - 30, y + 10, 1, (0.7, 0.9, 1), 5)
    arrow(c, x + 50, y + 10, x + 115, y + 10, 1, (0.7, 0.9, 1), 5)


def ic_plusminus(c, x, y, T):
    circ(c, x - 90, y, 62, GREEN, 1)
    line(c, x - 90 - 30, y, x - 90 + 30, y, WHITE, 12)
    line(c, x - 90, y - 30, x - 90, y + 30, WHITE, 12)
    circ(c, x + 90, y, 62, RED, 1)
    line(c, x + 90 - 30, y, x + 90 + 30, y, WHITE, 12)


def ic_rep(c, x, y, T):
    router(c, x - 150, y + 30, 1.3, 1, T)
    repeater(c, x + 10, y + 10, 1.9, 1, T)
    waves(c, x + 10, y + 10, T, (0.6, 0.85, 1), 120, 0.8, n=3, a0=-0.6, a1=0.6)


def ic_plc(c, x, y, T):
    plc(c, x - 130, y, 2.0, 1, T, eth=True)
    plc(c, x + 130, y, 2.0, 1, T, wifi=True)
    line(c, x - 90, y + 76, x + 90, y + 76, YELLOW, 6)
    flow(c, [(x - 90, y + 76), (x + 90, y + 76)], T, YELLOW, 1, n=4, r=7)


def ic_cmp(c, x, y, T):
    node(c, x - 150, y, 1.6, "main", 1, T)
    repeater(c, x, y, 1.6, 1, T)
    plc(c, x + 150, y, 1.6, 1, T, wifi=True)


def ic_house(c, x, y, T):
    poly(c, [(x - 130, y - 20), (x, y - 110), (x + 130, y - 20)], (0.9, 0.5, 0.4), 1)
    rr(c, x - 110, y - 20, 220, 130, 4, (0.95, 0.96, 1.0), 1)
    rr(c, x - 20, y + 40, 40, 70, 3, (0.5, 0.35, 0.25), 1)
    wifi_icon(c, x + 70, y + 40, 1.6, 3, BLUE)


def ic_check(c, x, y, T):
    check(c, x, y, 90)


def block_title(i, lines, sub, narr, icon):
    def draw(c, q):
        block_bg_floor(c)
        a = q.ap(0, 0.7, 0.0)
        tt = q.T
        pill(c, 780, 190, f"BLOQUE {i}", ORANGE, ap(tt, 0.4, 0.5), 30)
        for k, ln in enumerate(lines):
            s = ap(tt, 0.7 + 0.2 * k, 0.7)
            text(c, ln, 780, 262 + k * 64 - (1 - s) * 20, 52, WHITE, "c", True, s)
        text(c, sub, 780, 262 + len(lines) * 64 + 14, 25, (0.78, 0.9, 1), "c", False, ap(tt, 1.2, 0.7))
        icon(c, 780, 500, tt) if False else None
        s = ap(tt, 1.0, 0.8)
        c.save(); c.translate(0, (1 - s) * 30)
        icon(c, 780, 480, tt)
        c.restore()
    return dict(id=f"bloque{i}", bg="dark", chip=None, segs=[(narr, 0.7)], lead=1.0, tail=1.3, draw=draw,
                fade_in=0.6, fade_out=0.6)


# ================================================================= INTRO (aula)
AGENDA = ["Introducción: el WiFi y sus problemas", "¿Qué es una red Mesh?", "¿Cómo funciona una red Mesh?",
          "Ventajas y desventajas", "El repetidor WiFi", "Los dispositivos PLC", "Comparación visual",
          "Ejemplo práctico: la casa de Lucía", "Repaso y test de 5 preguntas"]


def d_intro(c, q):
    T = q.T
    text(c, "Redes WiFi Mesh, repetidores y PLC", 770, 108, 36, INK, "c", True, ap(T, 0.4, 0.8))
    text(c, "Clase de tecnología · sin conocimientos previos", 770, 146, 19, (0.4, 0.45, 0.6), "c", False, ap(T, 0.9, 0.8))
    for i, s in enumerate(AGENDA):
        cue = 4 if i < 3 else 5 if i < 7 else 6
        k = i if i < 3 else i - 3 if i < 7 else i - 7
        a = ap(T, q.cues[cue] + 0.35 * k + 0.2, 0.6)
        y = 196 + i * 33
        circ(c, 362, y, 13, [BLUE, TEAL, PURPLE][i % 3], a)
        text(c, str(i + 1), 362, y, 15, WHITE, "c", True, a)
        text(c, s, 388 + (1 - a) * 30, y, 21, INK, "l", i in (1, 2, 4, 5), a)
    # alumnos
    person(c, 1075, 632, 0.82, LUCIA, T, 0, hold="phone", face="happy", flip=True)
    person(c, 1180, 632, 0.82, PABLO, T + 1.3, 0, hold="laptop", face="happy", flip=True)


INTRO = dict(id="intro", bg="class", chip="CLASE · INTRODUCCIÓN", wave=True, lead=1.0,
             segs=["¡Hola, bienvenidos y bienvenidas a clase! Soy el profesor Marcos, y hoy vamos a aprender, desde cero, qué es una red WiFi Mesh.",
                   "Veremos cómo funciona, y en qué se diferencia de otras dos soluciones muy conocidas para mejorar el WiFi de casa: los repetidores y los dispositivos PLC.",
                   "Esta lección se basa en un artículo de Xataka Basics, pero no vamos a leerlo sin más. Lo vamos a desarrollar con calma, con dibujos, con ejemplos y con mucha paciencia.",
                   "No necesitas ningún conocimiento previo de redes. Solo tienes que acompañarme. Y para empezar, mira el plan de hoy en la pizarra.",
                   "Primero, una introducción: qué es el WiFi y por qué a veces no llega bien a toda la casa. Segundo, qué es una red Mesh. Y tercero, cómo funciona por dentro.",
                   "Cuarto, sus ventajas y desventajas. Quinto, los repetidores WiFi. Sexto, los dispositivos PLC. Y séptimo, una comparación visual de las tres soluciones.",
                   "Octavo, un ejemplo práctico con una casa de varias habitaciones. Y noveno, un repaso final con un pequeño test de cinco preguntas. ¡Empezamos!"],
             point=[(3, 0.2, 770, 104), (4, 0.3, 480, 196), (4, 4.2, 480, 262), (5, 0.3, 450, 295), (5, 5.5, 520, 394),
                    (6, 0.3, 520, 460), (6, 5.0, 520, 460), (6, 9.5, None, None)],
             draw=d_intro)


# ================================================================= BLOQUE 1
B1T = block_title(1, ["Introducción", "El WiFi y sus problemas"], "¿Por qué a veces no llega a toda la casa?",
                  "Bloque uno. Introducción. Antes de hablar de mallas, repetidores y cables, vamos a entender qué es una red WiFi, y por qué a veces falla dentro de casa.",
                  ic_wifi)

DEV = dict(phone=(1010, 250), laptop=(1030, 470), tv=(560, 500), tab=(1130, 360))


def d_wifi(c, q):
    T = q.T
    R = (780, 390)
    # cable de la operadora
    cl = q.ap(1, 0.8)
    cloud(c, 520, 150, 1.4, ap(T, 0.4, 0.8))
    if cl > 0:
        pts = [(520, 200), (520, 390), (730, 390)]
        line(c, 520, 200, 520, 390, ORANGE, 7, cl)
        line(c, 520, 390, 730, 390, ORANGE, 7, cl)
        flow(c, pts, T, ORANGE, cl, n=4, speed=0.3, r=6)
        label(c, 520, 290, "Línea de la operadora", ORANGE, cl, 17, 500, 250) if False else None
        tag(c, 520, 270, "Línea de la operadora", ORANGE, cl, 17)
    # ondas
    wv = q.ap(2, 0.8)
    waves(c, R[0], R[1] - 10, T, BLUE, 330, wv, n=4, lw=5, speed=0.3)
    router(c, R[0], R[1], 1.5, 1, T, glow=BLUE if wv > 0.1 else None)
    if q.has(1):
        label(c, 780, 330, "Rúter de la operadora", BLUE, q.ap(1, 0.6), 19, 780, 262) if not q.has(2) else None
    # dispositivos
    ds = q.ap(3, 0.8)
    devs = [("phone", DEV["phone"]), ("laptop", DEV["laptop"]), ("tv", DEV["tv"])]
    if ds > 0:
        phone(c, *DEV["phone"], 1.6, ds)
        laptop(c, *DEV["laptop"], 1.5, ds)
        tv(c, *DEV["tv"], 1.4, ds)
        for nm, p in devs:
            mlink(c, R, p, T, ds, BLUE, n=2, lw=2.5)
        if not q.has(4):
            tag(c, 1010, 305, "Móvil", TEAL, ds, 16)
            tag(c, 1030, 520, "Portátil", TEAL, ds, 16)
            tag(c, 560, 545, "Tele inteligente", TEAL, ds, 16)
    # reparto de conexión
    d4 = q.ap(4, 0.8)
    if d4 > 0:
        phone(c, *DEV["tab"], 1.3, 3)
        mlink(c, R, DEV["tab"], T, d4, BLUE, n=1, lw=2.5)
        card(c, 860, 90, 360, 120, d4)
        text(c, "Conexión disponible", 1040, 112, 19, INK, "c", True, d4)
        n = 4
        w = 320 / n
        for i in range(4):
            rr(c, 880 + i * (w + 0) , 140, w - 6, 34, 8, [BLUE, TEAL, ORANGE, PURPLE][i], d4)
        text(c, "se reparte entre todos los dispositivos", 1040, 192, 15, (0.4, 0.45, 0.6), "c", False, d4)


WIFI = dict(id="b1_wifi", chip="BLOQUE 1 · INTRODUCCIÓN", lead=0.9,
            segs=["Empecemos por lo más básico. ¿Qué es una red WiFi? Es una forma de conectar tus dispositivos a Internet sin utilizar cables.",
                  "Todo empieza en la calle. Tu operadora trae Internet hasta tu casa, y lo recibe un aparato: el módem, o rúter, de la operadora.",
                  "Ese rúter es el corazón de tu red WiFi. Convierte la conexión en ondas de radio, que viajan por el aire en todas direcciones, como las ondas que se forman al lanzar una piedra a un estanque.",
                  "El teléfono, el portátil o la televisión inteligente tienen una pequeña antena que capta esas ondas. Así se conectan a Internet, sin enchufar ningún cable.",
                  "Y todos esos aparatos comparten la misma red. Cuantos más dispositivos hay conectados, más se reparte la conexión disponible entre ellos."],
            cam=[(2, 0.2, 780, 390, 1.7), (3, 0.0, 760, 340, 1.0)],
            point=[(0, 1.0, 520, 150), (1, 0.8, 600, 390), (2, 0.5, 780, 380), (3, 0.5, 1010, 250), (3, 4.0, 1030, 470),
                   (4, 0.2, 1040, 140), (4, 7.5, None, None)],
            draw=d_wifi)


def d_problem(c, q):
    T = q.T
    house(c, 1)
    # tintes de cobertura
    t6 = q.ap(6, 0.9)
    for i, col in ((4, GREEN), (1, YELLOW), (3, YELLOW), (5, YELLOW), (0, RED), (2, RED)):
        room_tint(c, i, col, 0.30 * t6)
    # ondas del rúter (con recorte a la casa)
    c.save(); clip_house(c)
    fa = 1 - 0.6 * q.ap(6, 0.5)
    waves(c, MAIN[0], MAIN[1] - 20, T, BLUE, 420, fa, n=4, lw=4, speed=0.28)
    c.restore()
    router(c, *MAIN, 1.2, 1, T)
    if not q.has(1):
        label(c, MAIN[0], MAIN[1] - 52, "Rúter", BLUE, q.ap(0, 0.8), 18, MAIN[0], MAIN[1] - 110)
    if q.has(0, 1.0) and not q.has(1):
        check(c, 790, 400, 20, q.ap(0, 0.5, 1.0))
        text(c, "WiFi perfecto", 790, 430, 16, GREEN, "c", True, q.ap(0, 0.5, 1.0))
    # Lucía
    la = q.ap(1, 0.7)
    if la > 0:
        lucia(c, T, "sad" if q.has(2) else "ok", la)
        phone(c, 535, 190, 1.6, la, 0, bad=True, T=T)
        if not q.has(3):
            tag(c, 535, 245, "Cargando…", RED, la, 16)
    # distancia
    d3 = q.ap(3, 0.8)
    if d3 > 0:
        c0 = (MAIN[0] - 10, MAIN[1] - 10)
        arrow(c, c0[0], c0[1], LUCIA_POS[0] + 30, LUCIA_POS[1] - 40, d3, ORANGE, 5, 1 if not q.has(4) else 0.35)
        arrow(c, LUCIA_POS[0] + 30, LUCIA_POS[1] - 40, c0[0], c0[1], d3, ORANGE, 5, 1 if not q.has(4) else 0.35)
        if not q.has(4):
            tag(c, 560, 395, "1. Distancia", ORANGE, d3, 22)
    # paredes
    d4 = q.ap(4, 0.8)
    if d4 > 0:
        for (x, y, w, h) in [(618, 196, 24, 120), (618, 340, 24, 12), (X0 + 2 * RW - 12, 140, 24, 60)]:
            pass
        box_hl(c, 616, 140, 28, 118, ORANGE, d4 if not q.has(5) else 0.35, T)
        box_hl(c, 470, 332, 120, 18, ORANGE, d4 if not q.has(5) else 0.35, T, r=8)
        box_hl(c, 616, 370, 28, 138, ORANGE, d4 if not q.has(5) else 0.35, T)
        if not q.has(5):
            tag(c, 630, 330, "2. Paredes", ORANGE, d4, 22)
    # interferencias
    d5 = q.ap(5, 0.8)
    if d5 > 0:
        # microondas
        rr(c, 435, 405, 60, 38, 5, (0.8, 0.82, 0.88), d5, (0.4, 0.42, 0.5), 2)
        rr(c, 440, 410, 36, 28, 3, (0.2, 0.22, 0.3), d5)
        for k in range(3):
            xs = 505 + k * 8
            pts = [(xs, 395), (xs + 6, 410), (xs - 4, 420), (xs + 6, 432)]
            line(c, xs, 392, xs + 6, 410, YELLOW, 3, d5 * (0.5 + 0.5 * math.sin(T * 8 + k)))
        # wifi vecinos
        for (x, y) in [(1150, 160), (1100, 380)]:
            wifi_icon(c, x, y, 1.4, 3, PINK, d5 * 0.9)
            for k in range(5):
                xs = x - 30 - k * 24 - ((T * 60) % 24)
                line(c, xs, y - 14 + 8 * math.sin(xs * 0.08 + T * 6), xs - 16, y - 2 + 8 * math.sin(xs * 0.08 + 1 + T * 6), PINK, 3, d5 * 0.7)
        if not q.has(6):
            tag(c, 1040, 330, "3. Interferencias", PINK, d5, 22)
    # leyenda
    if t6 > 0:
        card(c, 1010, 580, 210, 34, t6, WHITE)
        for k, (nm, col) in enumerate((("Buena", GREEN), ("Justa", YELLOW), ("Casi nada", RED))):
            circ(c, 1030 + k * 66, 597, 7, col, t6)
            text(c, nm, 1042 + k * 66, 597, 12, INK, "l", False, t6)


PROBLEM = dict(id="b1_problema", chip="BLOQUE 1 · INTRODUCCIÓN", lead=0.9,
               segs=["Ahora, el problema. Fíjate en esta casa. El rúter está en el salón, que es donde entra la conexión. Y en el salón, el WiFi va perfecto.",
                     "Pero ella es Lucía, que está en su dormitorio, al otro lado de la casa. Intenta ver un vídeo en el móvil, y apenas le llega señal.",
                     "¿Por qué ocurre esto? Porque la señal WiFi es una onda de radio, y las ondas pierden fuerza a medida que viajan.",
                     "Primer enemigo: la distancia. Cuanto más lejos estás del rúter, más débil llega la señal.",
                     "Segundo enemigo: las paredes. Cada muro que atraviesa la señal le quita fuerza, y si los muros son gruesos, todavía más.",
                     "Y tercer enemigo: las interferencias. Otras redes WiFi, otros aparatos electrónicos y otras ondas pueden estorbar a la señal, y empeorar la conexión.",
                     "El resultado: zonas de la casa con una señal estupenda, zonas con una señal justa, y zonas casi sin cobertura, que es justo donde está Lucía.",
                     ("Además, si muchos dispositivos usan la misma red a la vez, a cada uno le toca un trocito más pequeño de conexión. Para resolver todo esto existen tres soluciones principales. Vamos a conocerlas una por una.", 0.6)],
               cam=[(1, 0.2, 480, 280, 1.9), (3, 0.0, 600, 380, 1.15), (5, 0.0, 780, 340, 1.0)],
               point=[(0, 1.2, 690, 440), (1, 0.8, 430, 240), (3, 0.5, 600, 380), (4, 0.5, 630, 200), (5, 0.5, 480, 420),
                      (6, 0.5, 480, 300), (6, 5, 780, 460), (7, 0.2, None, None)],
               draw=d_problem)



def gear(c, x, y, r, col=GRAY, a=1.0, T=0):
    c.save(); c.translate(x, y); c.rotate(T * 0.8)
    for k in range(8):
        c.save(); c.rotate(k * math.pi / 4)
        rr(c, -r * 0.18, -r * 1.12, r * 0.36, r * 0.4, 2, col, a)
        c.restore()
    circ(c, 0, 0, r, col, a)
    circ(c, 0, 0, r * 0.45, (1, 1, 1), a)
    c.restore()


def fade_stage(q, i, nxt=True, d=0.7):
    a = q.ap(i, d)
    if nxt:
        a *= 1 - q.ap(i + 1, d) if i + 1 < len(q.cues) else 1
    return a


# ================================================================= BLOQUE 2
B2T = block_title(2, ["¿Qué es una red Mesh?"], "Nodos, satélites y una única red",
                  "Bloque dos. ¿Qué es una red Mesh? Vamos a explicarlo desde cero.", ic_mesh)

GP = [(520, 250), (700, 170), (900, 205), (1090, 270), (610, 430), (800, 400), (1020, 450)]
GE = [(0, 1), (1, 2), (2, 3), (0, 4), (1, 4), (1, 5), (2, 5), (3, 6), (5, 6), (4, 5), (2, 6), (0, 5)]


def d_meshdef(c, q):
    T = q.T
    # etapa 0-1: red de pesca / malla
    a0 = q.ap(0, 0.8) * (1 - q.ap(1, 0.7))
    if a0 > 0.01:
        for i in range(-2, 12):
            x = 420 + i * 70
            line(c, x, 140, x + 220, 540, (0.5, 0.58, 0.78), 3, a0)
            line(c, x + 220, 140, x, 540, (0.5, 0.58, 0.78), 3, a0)
        rr(c, 340, 140, 900, 420, 0, None, 0)
        card(c, 560, 270, 460, 160, a0, WHITE)
        text(c, "MESH", 790, 320, 64, BLUE, "c", True, a0)
        text(c, "significa  «malla»", 790, 392, 30, INK, "c", False, a0)
    a1 = q.ap(1, 0.8) * (1 - q.ap(2, 0.7))
    if a1 > 0.01:
        for (i, j) in GE:
            p, r_ = GP[i], GP[j]
            line(c, p[0], p[1], r_[0], r_[1], PURPLE, 3, a1 * 0.7, [8, 6], -T * 20)
        for k, p in enumerate(GP):
            circ(c, p[0], p[1], 15, TEAL if k else BLUE, a1)
            circ(c, p[0], p[1], 22 + 3 * math.sin(T * 3 + k), None, a1 * 0.4, TEAL, 2)
        flow(c, [GP[0], GP[1], GP[2], GP[3]], T, ORANGE, a1, n=3, speed=0.2, r=6)
        pill(c, 790, 90, "Red de malla = red «mallada»", PURPLE, a1, 24)
        text(c, "muchos puntos conectados entre sí por varios caminos", 790, 585, 20, INK, "c", False, a1)
    a2 = q.ap(2, 0.8) * (1 - q.ap(3, 0.7))
    if a2 > 0.01:
        rr(c, 460, 150, 650, 360, 40, (0.94, 0.97, 1.0), a2 * 0.9, BLUE, 4)
        pill(c, 785, 150, "UNA ÚNICA RED WiFi", BLUE, a2, 22)
        pos = [(580, 280), (760, 220), (950, 300), (700, 420)]
        for k, p in enumerate(pos):
            for m in range(k + 1, 4):
                line(c, p[0], p[1], pos[m][0], pos[m][1], PURPLE, 3, a2 * 0.6, [8, 6], -T * 20)
            node(c, p[0], p[1], 1.2, "main" if k == 3 else "sat", a2, T)
        text(c, "varios dispositivos trabajando juntos", 785, 480, 20, INK, "c", False, a2)
    a3 = q.ap(3, 0.8) * (1 - q.ap(4, 0.7))
    if a3 > 0.01:
        node(c, 620, 330, 1.7, "main", a3, T)
        node(c, 950, 330, 1.7, "sat", a3, T)
        mlink(c, (660, 330), (910, 330), T, a3, PURPLE, 3)
        pill(c, 790, 160, "Mínimo: 2 dispositivos", ORANGE, a3, 30)
        text(c, "y puede haber más, según el tamaño de la casa", 785, 520, 22, INK, "c", False, a3)
        text(c, "2", 620, 450, 40, BLUE, "c", True, a3 * 0.8)
        text(c, "+", 790, 330, 60, GRAY, "c", True, a3)
    a4 = q.ap(4, 0.8)
    if a4 > 0.01:
        # izq: un solo rúter / der: varios puntos
        for (x0, mult) in ((350, 0), (790, 1)):
            rr(c, x0, 130, 400, 300, 14, (0.97, 0.98, 1.0), a4, (0.5, 0.58, 0.78), 3)
        pill(c, 550, 110, "Un solo rúter", GRAY, a4, 20)
        pill(c, 990, 110, "Varios puntos", TEAL, a4, 20)
        g = cairo.RadialGradient(400, 280, 0, 400, 280, 200)
        c.save(); c.rectangle(350, 130, 400, 300); c.clip()
        cover(c, 0, 0, 0, BLUE, 0)
        c.restore()
        c.save(); c.rectangle(350, 130, 400, 300); c.clip()
        g.add_color_stop_rgba(0, 0.15, 0.45, 0.95, 0.4 * a4); g.add_color_stop_rgba(1, 0.15, 0.45, 0.95, 0)
        c.set_source(g); c.arc(400, 280, 200, 0, 7); c.fill(); c.restore()
        router(c, 400, 290, 0.9, a4, T)
        text(c, "no llega a todos los rincones", 550, 395, 17, RED, "c", True, a4)
        for k, (x, y) in enumerate([(850, 230), (990, 330), (1130, 230)]):
            c.save(); c.rectangle(790, 130, 400, 300); c.clip()
            g2 = cairo.RadialGradient(x, y, 0, x, y, 110)
            g2.add_color_stop_rgba(0, 0.08, 0.68, 0.64, 0.4 * a4); g2.add_color_stop_rgba(1, 0.08, 0.68, 0.64, 0)
            c.set_source(g2); c.arc(x, y, 110, 0, 7); c.fill(); c.restore()
            node(c, x, y, 0.8, "main" if k == 1 else "sat", a4, T)
        text(c, "la señal llega cerca de cada habitación", 990, 395, 17, GREEN, "c", True, a4)
        text(c, "Cuanto más repartidos los puntos de emisión, más cerca llega la señal.", 790, 500, 20, INK, "c", False, a4)


MESHDEF = dict(id="b2_definicion", chip="BLOQUE 2 · ¿QUÉ ES UNA RED MESH?", lead=0.9,
               segs=["Empecemos por la palabra. Mesh es una palabra inglesa que significa malla, como la malla de una red de pesca o de una red de seguridad.",
                     "Por eso a las redes mesh también se las llama redes de malla, o redes malladas. Fíjate en el dibujo: muchos puntos, todos conectados entre sí por varios caminos.",
                     "Una red WiFi mesh aplica esta idea a tu casa. En lugar de un único aparato que emite la señal, utiliza varios dispositivos que trabajan juntos, y forman una única red.",
                     "Según el artículo de Xataka, un sistema mesh necesita al menos dos dispositivos, y puede tener más, dependiendo del tamaño de tu casa.",
                     "¿Y por qué varios? Porque un único rúter, por bueno que sea, no llega a todos los rincones. Si repartimos varios puntos de emisión por la casa, la señal llega más cerca de cada habitación."],
               point=[(0, 0.5, 790, 320), (1, 1.0, 790, 100), (2, 0.8, 785, 150), (3, 0.8, 790, 160), (4, 1.0, 550, 110), (4, 7.5, 990, 110), (4, 12, None, None)],
               draw=d_meshdef)


def d_nodes(c, q):
    T = q.T
    house(c, 1)
    # cable de la operadora
    ca = q.ap(0, 0.8)
    cloud(c, 1120, 598, 0.8, ca)
    line(c, 1060, 598, 690, 598, ORANGE, 6, ca)
    line(c, 690, 598, 690, 552, ORANGE, 6, ca)
    flow(c, [(1060, 598), (690, 598), (690, 552)], T, ORANGE, ca, n=4, speed=0.3, r=5)
    rr(c, 655, 528, 70, 24, 6, (0.7, 0.72, 0.8), ca, (0.45, 0.47, 0.55), 2)
    text(c, "módem", 690, 540, 13, INK, "c", True, ca)
    # coberturas
    cv = q.ap(4, 1.2)
    if cv > 0:
        cover(c, *MAIN, 190, BLUE, cv)
        for p, nm in ((S_PAS, 1), (S_DORM, 2), (S_DESP, 3)):
            cover(c, *p, 170, TEAL, cv)
    # enlaces
    lk = q.ap(3, 0.9)
    if lk > 0:
        for p1, p2 in ((MAIN, S_PAS), (MAIN, S_DORM), (MAIN, S_DESP), (S_PAS, S_DORM), (S_PAS, S_DESP)):
            mlink(c, p1, p2, T, lk, PURPLE, 2, 3.5)
    # nodos
    na = q.ap(0, 0.8)
    node(c, *MAIN, 1.2, "main", na, T, glow=q.has(0) and not q.has(2))
    for i, p in enumerate((S_PAS, S_DORM, S_DESP)):
        a = q.ap(2, 0.8, 0.9 * i)
        if a > 0:
            node(c, *p, 1.2, "sat", a, T)
    if q.has(0) and not q.has(2):
        label(c, MAIN[0], MAIN[1] - 40, "Nodo principal", BLUE, q.ap(0, 0.6, 0.5), 20, 690, 390)
    if q.has(2) and not q.has(3):
        for p in (S_PAS, S_DORM, S_DESP):
            tag(c, p[0], p[1] - 62, "Satélite", TEAL, q.ap(2, 0.6, 0.8), 16)
    if q.has(3) and not q.has(4):
        tag(c, 790, 345, "Se comunican entre sí", PURPLE, lk, 20)
    # Lucía
    la = q.ap(5, 0.8)
    if la > 0:
        lucia(c, T, "happy", la)
        phone(c, 535, 190, 1.4, la, 3)
        mlink(c, (480, 262), S_DORM, T, la, GREEN, 2, 3)
        text(c, "¡Señal completa!", 440, 160, 18, GREEN, "c", True, la)


NODES = dict(id="b2_nodos", chip="BLOQUE 2 · ¿QUÉ ES UNA RED MESH?", lead=0.9,
             segs=["Vamos a verlo en la casa. En el salón colocamos el primer dispositivo, que se conecta al módem de la operadora. Es el nodo principal, también llamado rúter o estación base.",
                   "El nodo principal recibe Internet de tu operadora. Es el jefe de la red mesh, y el punto por donde entra la conexión a todo el sistema.",
                   "Después colocamos más dispositivos en otras zonas de la casa. Son los nodos secundarios, o satélites. El artículo también los llama puntos de acceso.",
                   "Fíjate en algo importante: los satélites no se limitan a recibir la señal del nodo principal. Se comunican con él, y también entre ellos. Esa es la malla.",
                   "Cada nodo cubre su zona, y las zonas se solapan un poco para que no queden huecos. Así la conexión se reparte por todas las habitaciones.",
                   "Y ahora Lucía, en su dormitorio, tiene un nodo muy cerca. Ya le llega la señal con fuerza, y el problema está resuelto."],
             cam=[(0, 0.3, 690, 480, 1.7), (2, 0.0, 760, 340, 1.0), (5, 0.0, 520, 270, 1.6), (5, 5.0, 760, 340, 1.0)],
             point=[(0, 0.5, 690, 470), (1, 1.0, 690, 530), (2, 0.5, 800, 205), (2, 3.5, 575, 215), (2, 6.5, 1165, 470),
                    (3, 0.5, 750, 330), (4, 0.5, 780, 340), (5, 0.8, 520, 220), (5, 8, None, None)],
             draw=d_nodes)


def phone_big(c, x, y, a=1.0, w=250, h=420):
    rr(c, x + 5, y + 8, w, h, 36, (0, 0, 0), 0.12 * a)
    rr(c, x, y, w, h, 36, (0.1, 0.12, 0.18), a)
    rr(c, x + 12, y + 14, w - 24, h - 28, 26, (0.96, 0.98, 1.0), a)


def key_icon(c, x, y, s=1.0, col=YELLOW, a=1.0):
    circ(c, x, y, 9 * s, None, a, col, 4 * s)
    line(c, x + 9 * s, y, x + 30 * s, y, col, 4 * s, a)
    line(c, x + 24 * s, y, x + 24 * s, y + 8 * s, col, 4 * s, a)
    line(c, x + 30 * s, y, x + 30 * s, y + 6 * s, col, 4 * s, a)


def d_ssid(c, q):
    T = q.T
    a0 = q.ap(0, 0.8)
    px, py = 930, 120
    phone_big(c, px, py, a0)
    text(c, "Redes WiFi", px + 125, py + 52, 20, INK, "c", True, a0)
    nets = [("MiCasaWiFi", 3, True), ("Vecino_5G", 2, False), ("Cafetería_Libre", 1, False), ("DIRECT-TV", 2, False)]
    for k, (nm, lv, on) in enumerate(nets):
        y = py + 100 + k * 62
        rr(c, px + 24, y - 24, 202, 50, 12, (0.88, 0.93, 1.0) if on else (0.97, 0.98, 1.0), a0, BLUE if on else LGRAY, 2)
        text(c, nm, px + 36, y, 16, INK, "l", on, a0)
        wifi_icon(c, px + 204, y + 6, 0.8, lv, BLUE if on else GRAY, a0)
    key_icon(c, px + 60, py + 370, 1.1, YELLOW, a0)
    text(c, "••••••••", px + 140, py + 372, 22, INK, "c", True, a0)
    if q.has(0, 1.2):
        box_hl(c, px + 22, py + 76, 206, 54, ORANGE, q.ap(0, 0.6, 1.2) * (1 - 0.6 * q.ap(1, 0.5)), T)
        fa = q.ap(0, 0.6, 1.2) * (1 - q.ap(1, 0.5))
        tag(c, 700, py + 102, "SSID = nombre de la red", ORANGE, fa, 20)
        arrow(c, 790, py + 102, px + 14, py + 102, q.ap(0, 0.6, 1.4), ORANGE, 4, fa)
    # nodos con el mismo nombre
    a1 = q.ap(1, 0.8) * (1 - q.ap(2, 0.8))
    if a1 > 0.01:
        pos = [(430, 220), (610, 170), (440, 400), (620, 380)]
        for k, p in enumerate(pos):
            node(c, p[0], p[1], 1.1, "main" if k == 0 else "sat", a1, T)
            tag(c, p[0], p[1] + 55, "MiCasaWiFi", BLUE, a1, 15)
            key_icon(c, p[0] - 22, p[1] + 88, 0.7, YELLOW, a1)
            arrow(c, p[0] + 30, p[1], px - 6, py + 103, a1 * q.ap(1, 0.9, 0.5 + 0.3 * k), BLUE, 2.5, 0.5, head=9)
        tag(c, 560, 540, "Un solo nombre · una sola contraseña", GREEN, a1, 20)
    a2 = q.ap(2, 0.8) * (1 - q.ap(3, 0.8))
    if a2 > 0.01:
        rr(c, 380, 220, 360, 270, 8, (0.85, 0.88, 0.96), a2, (0.45, 0.5, 0.65), 4)
        poly(c, [(360, 220), (560, 130), (760, 220)], (0.9, 0.55, 0.45), a2)
        for k in range(3):
            rr(c, 410 + k * 105, 360, 80, 130, 4, (0.5, 0.35, 0.25), a2)
            key_icon(c, 430 + k * 105, 300, 1.0, YELLOW, a2)
        text(c, "Da igual por qué puerta entres:", 560, 540, 20, INK, "c", True, a2)
        text(c, "sigues en el mismo edificio y con la misma llave", 560, 570, 18, INK, "c", False, a2)
        for k in range(3):
            arrow(c, 450 + k * 105, 600, 450 + k * 105, 500, a2 * 0 + 0.0, INK)
    a3 = q.ap(3, 0.8)
    if a3 > 0.01:
        phone(c, 500, 300, 2.4, a3, 3)
        circ(c, 500, 300, 120, None, a3 * 0.7, GREEN, 5)
        tag(c, 500, 450, "Sin cambiar de red", GREEN, a3, 22)
        tag(c, 500, 190, "Sin otra contraseña", ORANGE, a3, 22)
        # flechas en circuito
        c.new_path(); c.arc(500, 300, 160, 0.3, 2.6); setc(c, BLUE, a3); c.set_line_width(5); c.stroke()
        arrow(c, 440, 450, 400, 420, a3, BLUE, 5, 0)
        text(c, "La malla se encarga del resto", 500, 560, 20, INK, "c", True, a3)


SSID = dict(id="b2_ssid", chip="BLOQUE 2 · ¿QUÉ ES UNA RED MESH?", lead=0.9,
            segs=["Otro concepto clave: todos los nodos usan el mismo SSID y la misma contraseña. El SSID es, simplemente, el nombre de tu red WiFi: el que ves en la lista cuando buscas redes con el móvil.",
                  "En una red mesh, el nodo principal y todos los satélites comparten ese nombre y esa contraseña. Para tu móvil no hay cuatro redes distintas: hay una sola.",
                  "Es como un edificio con varias puertas. Da igual por cuál entres: sigues dentro del mismo edificio, y con la misma llave.",
                  "Por eso, al moverte por casa, no tienes que buscar otra red, ni escribir otra contraseña. Tu dispositivo ve una única red, y la malla se encarga del resto."],
            point=[(0, 1.2, 950, 220), (1, 0.8, 560, 540), (2, 0.8, 560, 330), (3, 0.8, 500, 300), (3, 9, None, None)],
            draw=d_ssid)


# ================================================================= BLOQUE 3
B3T = block_title(3, ["¿Cómo funciona", "una red Mesh?"], "Paso a paso: de la calle al móvil",
                  "Bloque tres. ¿Cómo funciona una red mesh? Lo vamos a ver paso a paso, desde que Internet llega a casa hasta que llega a tu móvil.",
                  ic_flow)


def d_flow(c, q):
    T = q.T
    CL, MO, MA = (440, 130), (440, 320), (680, 320)
    SA, SB, SC = (940, 170), (940, 470), (1150, 320)
    a = q.ap(0, 0.8)
    cloud(c, CL[0], CL[1], 1.3, a)
    rr(c, MO[0] - 46, MO[1] - 18, 92, 38, 10, (0.8, 0.82, 0.9), a, (0.45, 0.47, 0.55), 3)
    text(c, "Módem", MO[0], MO[1], 15, INK, "c", True, a)
    ca = q.ap(0, 0.8, 0.8)
    line(c, CL[0], CL[1] + 50, MO[0], MO[1] - 20, ORANGE, 7, ca)
    flow(c, [(CL[0], CL[1] + 50), (MO[0], MO[1] - 20)], T, ORANGE, ca, n=3, speed=0.3)
    if q.has(0) and not q.has(1):
        tag(c, 560, 210, "1 · Línea de la operadora", ORANGE, ca, 18)
    b = q.ap(1, 0.8)
    if b > 0:
        line(c, MO[0] + 46, MO[1], MA[0] - 30, MA[1], ORANGE, 7, b)
        flow(c, [(MO[0] + 46, MO[1]), (MA[0] - 30, MA[1])], T, ORANGE, b, n=2, speed=0.3)
    node(c, *MA, 1.5, "main", ap(T, 0.2, 0.8) if q.has(1) else 0, T, glow=q.has(1) and not q.has(2))
    if q.has(1) and not q.has(2):
        tag(c, 560, 262, "2 · Cable de red", ORANGE, b, 18)
        label(c, MA[0], MA[1] - 45, "Nodo principal", BLUE, q.ap(1, 0.7, 0.8), 19, MA[0] + 40, 200)
    d = q.ap(2, 0.9)
    if d > 0:
        waves(c, MA[0], MA[1], T, BLUE, 130, d, n=3, a0=math.pi * 0.6, a1=math.pi * 1.4, lw=4)
        phone(c, 560, 450, 1.3, d, 3)
        mlink(c, MA, (560, 450), T, d, BLUE, 1, 2.5)
        for S in (SA, SB, SC):
            node(c, *S, 1.3, "sat", d, T)
        for S in (SA, SB):
            mlink(c, MA, S, T, d, PURPLE, 2, 3.5)
        mlink(c, SA, SC, T, d, PURPLE, 2, 3.5)
        mlink(c, SB, SC, T, d, PURPLE, 2, 3.5)
        mlink(c, SA, SB, T, d * 0.8, PURPLE, 1, 3)
    if q.has(2) and not q.has(3):
        tag(c, 800, 250, "3 · Reparte", PURPLE, d, 18)
    # leyenda
    e = q.ap(3, 0.8)
    if e > 0:
        card(c, 350, 520, 880, 82, e * (1 if not q.has(5) else 0.0))
        if not q.has(5):
            line(c, 380, 546, 450, 546, PURPLE, 4, e, [8, 7])
            text(c, "Entre nodos: comunicación suele ser inalámbrica, en bandas distintas", 462, 546, 17, INK, "l", False, e)
            waves(c, 392, 580, T, BLUE, 26, e, n=2, a0=-2.5, a1=-0.6, lw=3)
            text(c, "A tus dispositivos: la red WiFi de siempre", 462, 580, 17, INK, "l", False, e)
        for S in (SA, SB, SC, MA):
            pass
    f = q.ap(4, 0.8) * (1 - q.ap(5, 0.7))
    if f > 0:
        card(c, 800, 90, 420, 130, f)
        text(c, "Tu ancho de banda queda libre", 1010, 116, 20, INK, "c", True, f)
        rr(c, 826, 140, 368, 24, 12, LGRAY, f)
        rr(c, 826, 140, 368, 24, 12, GREEN, f)
        text(c, "(depende del modelo concreto)", 1010, 188, 15, (0.4, 0.45, 0.6), "c", False, f)
    g = q.ap(5, 0.9)
    if g > 0:
        for S, ph in ((SA, (1050, 110)), (SB, (1060, 560)), (SC, (1190, 430))):
            phone(c, ph[0], ph[1], 1.2, g, 3)
            mlink(c, S, ph, T, g, BLUE, 1, 2.5)
            waves(c, *S, T, TEAL, 70, g * 0.8, n=2, lw=3)
        tag(c, 940, 240, "4 · Cada satélite emite WiFi", TEAL, g, 17)


FLOW = dict(id="b3_internet", chip="BLOQUE 3 · ¿CÓMO FUNCIONA?", lead=0.9,
            segs=["Vamos paso a paso. Paso uno: Internet llega a casa a través de la línea de tu operadora, hasta su módem o rúter.",
                  "Paso dos: ese equipo se conecta al nodo principal de la red mesh. En la práctica suele hacerse con un cable de red. El nodo principal recibe así la conexión, y es la puerta de entrada de Internet a toda tu red.",
                  "Paso tres: el nodo principal reparte esa conexión. Emite WiFi para los dispositivos que tiene cerca, y además la envía a los satélites.",
                  "Según el artículo, la comunicación entre el nodo principal y los satélites suele ser inalámbrica, pero no se realiza en las mismas bandas reservadas para tu red WiFi.",
                  "Eso significa que el tráfico interno de la malla no consume el ancho de banda de tus dispositivos. Esa parte queda libre para ti. Eso sí, depende del modelo concreto.",
                  "Y paso cuatro: cada satélite emite WiFi en su zona, con el mismo nombre y la misma contraseña, y cada dispositivo se conecta al nodo que mejor le conviene."],
            cam=[(2, 0.0, 800, 330, 1.0)],
            point=[(0, 0.5, 440, 130), (1, 0.5, 440, 320), (1, 4, 680, 320), (2, 0.5, 680, 320), (2, 5, 940, 170), (3, 0.5, 800, 560),
                   (4, 0.5, 1010, 140), (5, 0.5, 940, 470), (5, 7, None, None)],
            draw=d_flow)


# ---------------------------------------------------------- selección de nodo
def d_select(c, q):
    T = q.T
    PH = (560, 400)
    NA, NB, NC = (880, 270), (850, 470), (1130, 380)
    # tarjetas de factores
    facs = [("Distancia", ORANGE), ("Potencia de la señal", BLUE), ("Saturación del nodo", RED), ("Dispositivos conectados", PURPLE)]
    for k, (nm, col) in enumerate(facs):
        a = q.ap(2 + k, 0.7)
        x = 350 + k * 220
        card(c, x, 78, 205, 74, a, WHITE, col if q.has(2 + k) and not q.has(3 + k) else None)
        circ(c, x + 28, 115, 16, col, a)
        text(c, str(k + 1), x + 28, 115, 17, WHITE, "c", True, a)
        ptext(c, nm.split(" ", 1) if len(nm) > 14 else [nm], x + 126, 115 - (9 if len(nm) > 14 else 0), 15, INK, "c", True, a, 1.2)
    # nodos
    nodes = [("A", NA), ("B", NB), ("C", NC)]
    for nm, p in nodes:
        node(c, p[0], p[1], 1.3, "main" if nm == "B" else "sat", 1, T)
    mlink(c, NA, NB, T, 0.6, PURPLE, 1, 3)
    mlink(c, NB, NC, T, 0.6, PURPLE, 1, 3)
    mlink(c, NA, NC, T, 0.6, PURPLE, 1, 3)
    phone(c, *PH, 2.0, 1, 3)
    if q.ap(1, 0.8) > 0:
        a1 = q.ap(1, 0.8)
        text(c, "¿A qué nodo me conecto?", 560, 330, 20, INK, "c", True, a1) if not q.has(6) else None
        for nm, p in nodes:
            line(c, PH[0] + 40, PH[1], p[0] - 30, p[1], GRAY, 2.5, a1 * (0.9 if not q.has(6) else 0.25), [7, 6], -T * 15)
    chosen = NB
    # distancia
    a = q.ap(2, 0.8) * (1 - q.ap(3, 0.6))
    if a > 0.01:
        for (nm, p), lab in zip(nodes, ("media", "media", "lejos")):
            pass
        for (nm, p), lab, col in ((nodes[0], "cerca", GREEN), (nodes[1], "cerca", GREEN), (nodes[2], "lejos", RED)):
            mx, my = (PH[0] + p[0]) / 2, (PH[1] + p[1]) / 2
            tag(c, mx, my - 15, lab, col, a, 15)
        text(c, "A", NA[0], NA[1] - 52, 18, INK, "c", True, a)
    a = q.ap(3, 0.8) * (1 - q.ap(4, 0.6))
    if a > 0.01:
        for p, lv in ((NA, 2), (NB, 3), (NC, 1)):
            wifi_icon(c, p[0] + 55, p[1] - 5, 1.2, lv, BLUE, a)
    a = q.ap(4, 0.8) * (1 - q.ap(5, 0.6))
    if a > 0.01:
        for p, fr, col in ((NA, 0.9, RED), (NB, 0.3, GREEN), (NC, 0.5, YELLOW)):
            pill_text_bar(c, p[0] - 40, p[1] + 52, 80, 10, fr, col, a)
            text(c, "ocupado", p[0], p[1] + 76, 13, INK, "c", False, a)
    a = q.ap(5, 0.8) * (1 - q.ap(6, 0.6))
    if a > 0.01:
        for p, n in ((NA, 6), (NB, 1), (NC, 3)):
            for k in range(n):
                circ(c, p[0] - 40 + k * 15, p[1] + 58, 6, PURPLE, a)
    # decisión
    d = q.ap(6, 0.9)
    if d > 0:
        line(c, PH[0] + 40, PH[1], chosen[0] - 30, chosen[1], GREEN, 6, d)
        flow(c, [(PH[0] + 40, PH[1]), (chosen[0] - 30, chosen[1])], T, GREEN, d, n=3, speed=0.5, r=6)
        check(c, chosen[0] + 55, chosen[1] - 45, 22, d)
        tag(c, 700, 560, "La red elige el mejor nodo, sola", GREEN, d, 22)
    e = q.ap(7, 0.9)
    if e > 0:
        laptop(c, 560, 270, 1.5, e, 3)
        text(c, "★", 612, 232, 44, YELLOW, "c", True, e)
        tag(c, 560, 325, "Dispositivo prioritario", ORANGE, e, 17)


SELECT = dict(id="b3_seleccion", chip="BLOQUE 3 · ¿CÓMO FUNCIONA?", lead=0.9,
              segs=["¿Y cómo decide la red a qué nodo se conecta cada dispositivo? Esta es una de las grandes ventajas de la malla.",
                    "La red mesh analiza el estado de cada nodo, y decide cuál ofrece la mejor cobertura para cada dispositivo que se conecta.",
                    "El artículo menciona varios factores. Primero: la distancia a la que estás de cada satélite.",
                    "Segundo: la potencia de la señal de cada uno.",
                    "Tercero: la saturación de los nodos. Es decir, lo ocupado que está cada uno.",
                    "Y cuarto: la cantidad de dispositivos que ya tiene conectados cada nodo.",
                    "Con todo esto, el sistema elige el mejor nodo para cada dispositivo. Y lo hace de forma automática, sin que tú tengas que hacer nada.",
                    "Si quieres algo de control, estas redes también permiten, por ejemplo, priorizar un dispositivo concreto para que tenga mejor señal, si la tarea que realiza es más importante."],
              point=[(1, 0.5, 560, 400), (2, 0.3, 350 + 100, 115), (3, 0.3, 570, 115), (4, 0.3, 790, 115), (5, 0.3, 1010, 115),
                     (6, 0.8, 850, 470), (7, 0.8, 560, 270), (7, 9, None, None)],
              draw=d_select)


# ---------------------------------------------------------- nodo que falla
def d_fail(c, q):
    T = q.T
    house(c, 1)
    pab = (800, 300)
    fail = q.ap(1, 0.5)
    cv = 1
    cover(c, *MAIN, 170, BLUE, 0.8)
    cover(c, *S_DORM, 150, TEAL, 0.8)
    cover(c, *S_DESP, 150, TEAL, 0.8)
    cover(c, *S_PAS, 150, TEAL, 0.8 * (1 - fail))
    node(c, *MAIN, 1.2, "main", 1, T)
    node(c, *S_DORM, 1.2, "sat", 1, T)
    node(c, *S_DESP, 1.2, "sat", 1, T)
    node(c, *S_PAS, 1.2, "sat", 1 - 0.55 * fail, T)
    for p1, p2 in ((MAIN, S_DORM), (MAIN, S_DESP), (S_DORM, S_PAS), (S_PAS, S_DESP)):
        mlink(c, p1, p2, T, 0.8 * (1 - fail) if (S_PAS in (p1, p2)) else 0.8, PURPLE, 1, 3)
    mlink(c, MAIN, S_PAS, T, 0.8 * (1 - fail), PURPLE, 1, 3)
    person(c, pab[0], pab[1], 0.5, PABLO, T, 0, hold="laptop", face="happy" if not q.has(1) or q.has(2) else "think")
    # enlace de Pablo
    if not q.has(1):
        mlink(c, (pab[0], pab[1] - 70), (S_PAS[0], S_PAS[1] + 30), T, 1, GREEN, 2, 3.5)
        label(c, pab[0] + 30, pab[1] - 50, "Pablo", TEAL, q.ap(0, 0.8), 18, 940, 290)
        tag(c, 940, 330, "Conectado al nodo del pasillo", GREEN, q.ap(0, 0.8, 0.8), 15)
    if q.has(1):
        # humo + X
        cross(c, S_PAS[0], S_PAS[1] - 55, 20, fail)
        tag(c, S_PAS[0] + 110, S_PAS[1] - 55, "Nodo caído", RED, fail, 17)
        for k in range(3):
            y = S_PAS[1] - 40 - ((T * 30 + k * 20) % 60)
            circ(c, S_PAS[0] + 10 * math.sin(T * 3 + k), y, 7, (0.5, 0.5, 0.55), 0.35 * fail)
    g = q.ap(2, 0.8)
    if g > 0:
        mlink(c, (pab[0], pab[1] - 70), (MAIN[0] + 10, MAIN[1] - 40), T, g, GREEN, 3, 4)
        tag(c, 760, 400, "Redirigido al siguiente mejor nodo", GREEN, g, 17)
    if q.has(3):
        check(c, pab[0] + 60, pab[1] - 70, 18, q.ap(3, 0.6))
    if q.has(4):
        a = q.ap(4, 0.9)
        card(c, 1000, 570, 230, 40, a * 0)  # sin uso
        room_tint(c, 1, YELLOW, 0.18 * a)
        tag(c, 780, 130, "Si era el único que cubría una zona, esa zona perderá calidad", ORANGE, a, 15)


FAIL = dict(id="b3_fallo", chip="BLOQUE 3 · ¿CÓMO FUNCIONA?", lead=0.9,
            segs=["¿Qué pasa si un nodo deja de funcionar? Imagina que Pablo está en el pasillo, conectado al nodo del pasillo.",
                  "De repente, ese satélite tiene un problema, o pierde la conexión.",
                  "La red mesh lo detecta, y redirige automáticamente a Pablo hacia el siguiente nodo con mejor conexión.",
                  "Para Pablo, el cambio puede pasar casi desapercibido. Y para ello no ha tenido que tocar nada: lo ha hecho todo la propia red.",
                  "Esto lo diferencia mucho de otras soluciones, como veremos enseguida con los repetidores. Eso sí: si el nodo que falla era el único que cubría una zona, esa zona perderá calidad, claro."],
            cam=[(0, 0.2, 790, 270, 1.5), (3, 0.0, 760, 340, 1.0)],
            point=[(0, 0.5, 800, 240), (1, 0.4, 800, 205), (2, 0.5, 700, 440), (3, 0.5, 800, 250), (4, 0.5, 780, 150), (4, 7, None, None)],
            draw=d_fail)


# ---------------------------------------------------------- caminando por la casa
WALK_PTS = [(430, 255), (790, 255), (790, 445), (1090, 455)]
NODES_W = [("el dormitorio", S_DORM), ("el pasillo", S_PAS), ("el salón (principal)", MAIN), ("el despacho", S_DESP)]


def walk_pos(u):
    segs = [math.hypot(WALK_PTS[i + 1][0] - WALK_PTS[i][0], WALK_PTS[i + 1][1] - WALK_PTS[i][1]) for i in range(3)]
    tot = sum(segs)
    d = clamp(u) * tot
    for i, s in enumerate(segs):
        if d <= s:
            f = d / s
            return (lerp(WALK_PTS[i][0], WALK_PTS[i + 1][0], f), lerp(WALK_PTS[i][1], WALK_PTS[i + 1][1], f)), tot
        d -= s
    return WALK_PTS[-1], tot


def t_at_u(keys, u):
    for (ta, ua), (tb, ub) in zip(keys, keys[1:]):
        if ua <= u <= ub:
            return lerp(ta, tb, (u - ua) / (ub - ua))
    return keys[-1][0]


def node_idx(u):
    return 0 if u < 0.3 else 1 if u < 0.55 else 2 if u < 0.8 else 3


def d_walk(c, q):
    T = q.T
    keys = [(q.cues[1] + 1.5, 0.0), (q.cues[2] + 9.0, 0.42), (q.cues[4] + 0.5, 0.64), (q.cues[5] - 1.0, 1.0)]
    u = 0.0
    for (ta, ua), (tb, ub) in zip(keys, keys[1:]):
        if T >= ta:
            u = lerp(ua, ub, clamp((T - ta) / (tb - ta)))
    t0 = keys[0][0]
    t1 = keys[-1][0]
    pos, tot = walk_pos(u)
    caveat = q.ap(5, 0.9)
    c.save()
    house(c, 1 - 0.0 * caveat)
    for p, col in ((MAIN, BLUE), (S_PAS, TEAL), (S_DORM, TEAL), (S_DESP, TEAL)):
        cover(c, *p, 160, col, 0.8)
    for p1, p2 in ((MAIN, S_PAS), (MAIN, S_DORM), (MAIN, S_DESP), (S_PAS, S_DORM), (S_PAS, S_DESP)):
        mlink(c, p1, p2, T, 0.5, PURPLE, 1, 2.5)
    ni = node_idx(u)
    for k, (nm, p) in enumerate(NODES_W):
        node(c, *p, 1.2, "main" if p == MAIN else "sat", 1, T, glow=(k == ni and q.has(1)))
    if q.has(1):
        a = q.ap(1, 0.8)
        walking = 0 < u < 1
        ph = (pos[0], pos[1] - 62)
        tgt = NODES_W[ni][1]
        mlink(c, ph, (tgt[0], tgt[1] + 5), T, a, GREEN, 3, 4)
        person(c, pos[0], pos[1], 0.5, LUCIA, T, 0, hold="phone", face="happy", walk=(T * 7) if walking else 0, a=a)
        # destello al cambiar de nodo
        for th in (0.3, 0.55, 0.8):
            tu = t_at_u(keys, th)
            if tu <= T < tu + 1.6:
                k = (T - tu) / 1.6
                circ(c, pos[0], pos[1] - 60, 20 + 90 * k, None, 1 - k, ORANGE, 5)
                tag(c, pos[0], pos[1] - 130, "¡Cambio de nodo automático!", ORANGE, 1 - 0.5 * k, 17)
    # HUD del móvil
    ha = q.ap(0, 0.8)
    rr(c, 960, 84, 270, 62, 16, WHITE, 0.95 * ha, BLUE, 2)
    wifi_icon(c, 990, 124, 1.2, 3, BLUE, ha)
    text(c, "MiCasaWiFi", 1010, 105, 17, INK, "l", True, ha)
    cur = NODES_W[ni][0] if q.has(1) else "dormitorio"
    text(c, "Conectada a " + cur, 1010, 129, 13, (0.4, 0.45, 0.6), "l", False, ha)
    # aviso final
    if caveat > 0:
        rr(c, 340, 90, 890, 480, 24, (0.97, 0.98, 1.0), 0.97 * caveat, BLUE, 3)
        text(c, "¿Un cambio sin cortes? Depende de…", 785, 135, 30, INK, "c", True, caveat)
        for k, (nm, ic) in enumerate((("Tus dispositivos", "p"), ("La configuración del sistema", "g"))):
            a = q.ap(6, 0.7, 0.4 * k)
            x = 560 + k * 450
            if ic == "p":
                phone(c, x - 330 + 100, 270, 2.3, a, 3)
                laptop(c, x - 200 + 100, 280, 1.5, a, 3)
            else:
                gear(c, x - 200, 270, 52, PURPLE, a, T)
            text(c, nm, x - 150 + 0, 360, 22, INK, "c", True, a) if False else text(c, nm, 560 if ic == "p" else 1000, 370, 22, INK, "c", True, a)
        a = q.ap(7, 0.8)
        if a > 0:
            rr(c, 420, 430, 730, 100, 18, (1.0, 0.95, 0.85), a, ORANGE, 3)
            text(c, "⚠  No se garantiza una ausencia absoluta de cortes", 785, 470, 24, INK, "c", True, a)
            text(c, "Lo normal es un cambio muy suave, pero no es una promesa matemática", 785, 505, 18, INK, "c", False, a)
    c.restore()


WALK = dict(id="b3_caminando", chip="BLOQUE 3 · ¿CÓMO FUNCIONA?", lead=0.9,
            segs=["Y ahora, la demostración más visual. Mira a Lucía: va a recorrer la casa con el móvil en la mano, mientras sigue viendo su vídeo.",
                  "Empieza en su dormitorio, conectada al nodo más cercano. Fíjate en el cuadro de arriba: el nombre de la red es MiCasaWiFi.",
                  "Al caminar hacia el pasillo, se aleja de ese nodo y se acerca a otro. En algún momento, el sistema decide que el mejor nodo ya es el siguiente, y su móvil pasa a él.",
                  "Fíjate en lo que no hace Lucía: no abre los ajustes, no elige otra red, no escribe otra contraseña. Solo camina, y el nombre de la red sigue siendo el mismo.",
                  "Baja al salón, donde está el nodo principal. Después llega al despacho, y de nuevo su móvil cambia de nodo, sin que ella haga nada.",
                  "Ahora, una aclaración importante. Según el artículo, al moverte entre habitaciones no deberías notar microcortes. Pero conviene ser prudentes.",
                  "La calidad de ese cambio depende de tus dispositivos, es decir, de cómo gestione el móvil o el portátil el salto de un nodo a otro, y también de la configuración del sistema mesh.",
                  "Por tanto, no se puede garantizar una ausencia absoluta de cortes en todos los casos. Lo habitual es que el cambio sea muy suave, pero no es una promesa matemática."],
            cam=[(1, 0.5, 780, 340, 1.0)],
            point=[(0, 1.0, 1100, 110), (1, 0.5, 575, 215), (3, 0.8, 1100, 110), (5, 0.8, 785, 135), (6, 0.8, 560, 300),
                   (6, 7.0, 1000, 280), (7, 0.8, 785, 470), (7, 9, None, None)],
            draw=d_walk)


# ================================================================= BLOQUE 4
B4T = block_title(4, ["Ventajas y", "desventajas de Mesh"], "Seis ventajas y cinco inconvenientes",
                  "Bloque cuatro. Ventajas y desventajas de las redes mesh.", ic_plusminus)


def strip(c, x, y, w, n=3, h=170, a=1.0, tints=None, names=None):
    rw = w / n
    for i in range(n):
        rr(c, x + i * rw, y, rw, h, 0, FLOORS[i % 6], a)
        if tints and tints[i]:
            rr(c, x + i * rw, y, rw, h, 0, tints[i][0], tints[i][1] * a)
        if names:
            text(c, names[i].upper(), x + i * rw + 10, y + 14, 12, (0.45, 0.5, 0.62), "l", True, a)
    for i in range(1, n):
        line(c, x + i * rw, y, x + i * rw, y + h / 2 - 25, (0.32, 0.36, 0.48), 6, a, cap=cairo.LINE_CAP_BUTT)
        line(c, x + i * rw, y + h / 2 + 25, x + i * rw, y + h, (0.32, 0.36, 0.48), 6, a, cap=cairo.LINE_CAP_BUTT)
    rr(c, x, y, w, h, 0, None, a, (0.32, 0.36, 0.48), 8)


def cov_clip(c, x, y, r, col, a, box):
    c.save(); c.rectangle(*box); c.clip()
    g = cairo.RadialGradient(x, y, 0, x, y, r)
    g.add_color_stop_rgba(0, col[0], col[1], col[2], 0.45 * a)
    g.add_color_stop_rgba(1, col[0], col[1], col[2], 0)
    c.set_source(g); c.arc(x, y, r, 0, 7); c.fill(); c.restore()


def adv1(c, tt, T, a):
    box = (400, 250, 760, 170)
    p = ap(tt, 2.5, 1.0)
    strip(c, 400, 250, 760, 3, 170, a, [(GREEN, 0.0), (YELLOW if p < 0.5 else GREEN, 0.0), (RED, 0.25 * (1 - p))], ["Salón", "Pasillo", "Dormitorio"])
    cov_clip(c, 480, 335, 230, BLUE, a, box)
    waves(c, 480, 325, T, BLUE, 200, a * 0.7, n=3, lw=3)
    router(c, 480, 340, 0.8, a, T)
    if p > 0:
        for x in (780, 1040):
            cov_clip(c, x, 335, 170, TEAL, a * p, box)
            node(c, x, 340, 0.9, "sat", a * p, T)
        mlink(c, (480, 340), (780, 340), T, a * p, PURPLE, 1, 3)
        mlink(c, (780, 340), (1040, 340), T, a * p, PURPLE, 1, 3)
        phone(c, 1100, 380, 1.1, a * p, 3)
    pill(c, 780, 470, "Con un solo rúter" if p < 0.5 else "Con nodos repartidos", GRAY if p < 0.5 else TEAL, a, 22)
    text(c, "la señal llega a las zonas más alejadas del módem" if p > 0.5 else "el dormitorio queda con poca señal", 780, 515, 19, INK, "c", False, a)


def adv2(c, tt, T, a):
    gear(c, 780, 300, 50, PURPLE, a, T)
    text(c, "decide", 780, 300, 15, PURPLE, "c", True, a)
    ns = [(530, 400), (1030, 400), (780, 480)]
    for p in ns:
        node(c, p[0], p[1], 1.1, "sat", a, T)
        line(c, 780, 340, p[0], p[1] - 30, PURPLE, 2, a * 0.5, [6, 6])
    ang = tt * 0.7
    ph = (780 + 250 * math.sin(ang) * 1.0, 395 - 0 * ang)
    ph = (780 + 250 * math.sin(ang), 420 + 0 * ang)
    phone(c, ph[0], 340 + 20 * math.cos(ang * 2), 1.2, a, 3)
    best = min(ns, key=lambda p: abs(p[0] - ph[0]) + (0 if p[1] < 450 else 120))
    line(c, ph[0], 340 + 20 * math.cos(ang * 2) + 30, best[0], best[1] - 30, GREEN, 4, a)
    pill(c, 780, 535, "Decisiones automáticas, en tiempo real", GREEN, a, 21)


def adv3(c, tt, T, a):
    m = ap(tt, 1.5, 1.2)
    starts = [(460, 240), (1100, 240), (460, 460), (1100, 460)]
    for k, (sx, sy) in enumerate(starts):
        x, y = lerp(sx, 780, m), lerp(sy, 350, m)
        node(c, x, y - 40 * (1 - m) if m < 1 else 0 + y, 1.0, "sat", a * (1 - 0.0), T) if m < 0.99 else None
        tag(c, x, y + 50 * (1 - m), "MiCasaWiFi", BLUE, a * (1 - 0.6 * m), 16)
    if m > 0.8:
        wifi_icon(c, 780, 330, 3.4, 3, BLUE, a)
        tag(c, 780, 420, "MiCasaWiFi", BLUE, a, 26)
        text(c, "un solo nombre · una sola contraseña", 780, 490, 21, INK, "c", True, a * ap(tt, 2.4, 0.6))
    phone(c, 1100, 420, 1.3, a * m, 3)


def adv4(c, tt, T, a):
    ns = [(580, 440), (780, 440), (980, 440)]
    p = ap(tt, 2.2, 1.4)
    for k, nd in enumerate(ns):
        node(c, nd[0], nd[1], 1.1, "main" if k == 1 else "sat", a, T)
    meters = [lerp(0.95, 0.4, p), lerp(0.1, 0.4, p), lerp(0.1, 0.4, p)]
    for k, nd in enumerate(ns):
        pill_text_bar(c, nd[0] - 40, nd[1] + 50, 80, 10, meters[k], RED if meters[k] > 0.7 else GREEN, a)
    for k in range(8):
        sx, sy = 520 + (k % 4) * 30, 250 - (k // 4) * 34
        tx = ns[k % 3][0] + (-26 + 26 * (k // 3)), 270 + 0
        x, y = lerp(sx, tx[0], p), lerp(sy, 290 - (k // 3) * 12, p)
        dst = ns[0] if p < 0.5 else ns[k % 3]
        line(c, x, y + 14, dst[0], dst[1] - 36, RED if p < 0.5 else GREEN, 1.6, a * 0.45)
        phone(c, x, y, 0.55, a, 3)
    pill(c, 780, 540, "Todos en un nodo" if p < 0.5 else "Repartidos entre los nodos", RED if p < 0.5 else GREEN, a, 21)


def adv5(c, tt, T, a):
    p = ap(tt, 2.0, 1.2)
    box = (400, 250, 760, 170)
    strip(c, 400, 250, 760, 3, 170, a * 0.0 + a, [(RED, 0.18 * (1 - p)) if k == 2 else None for k in range(3)], ["Salón", "Despacho", "Terraza"])
    node(c, 480, 340, 0.9, "main", a, T)
    node(c, 780, 340, 0.9, "sat", a, T)
    cov_clip(c, 480, 335, 200, BLUE, a, box)
    cov_clip(c, 780, 335, 190, TEAL, a, box)
    mlink(c, (480, 340), (780, 340), T, a, PURPLE, 1, 3)
    if p > 0:
        y = lerp(120, 340, sm(clamp(p * 1.4)))
        node(c, 1040, y, 0.9, "sat", a, T)
        if p > 0.7:
            cov_clip(c, 1040, 335, 190, TEAL, a * (p - 0.7) / 0.3, box)
            mlink(c, (780, 340), (1040, 340), T, a * (p - 0.7) / 0.3, PURPLE, 1, 3)
        circ(c, 1040, 235, 20, GREEN, a * (1 - p) + 0.01)
        text(c, "+", 1040, 235, 28, WHITE, "c", True, a * (1 - p))
    pill(c, 780, 470, "Más nodos = más cobertura", GREEN if p > 0.5 else GRAY, a, 22)
    text(c, "en muchos sistemas puedes seguir añadiendo nodos", 780, 515, 19, INK, "c", False, a)


def adv6(c, tt, T, a):
    px, py = 450, 160
    phone_big(c, px, py, a, 220, 400)
    text(c, "Mi red mesh", px + 110, py + 52, 17, INK, "c", True, a)
    rows = ["Nodo salón", "Nodo pasillo", "Nodo dormitorio"]
    for k, nm in enumerate(rows):
        y = py + 100 + k * 54
        rr(c, px + 22, y - 20, 176, 42, 10, (0.9, 0.94, 1.0), a)
        text(c, nm, px + 32, y, 13, INK, "l", True, a)
        on = not (k == 1 and ap(tt, 3.0, 0.3) > 0.5)
        rr(c, px + 150, y - 9, 36, 18, 9, GREEN if on else GRAY, a)
        circ(c, px + 177 if on else px + 159, y, 7, WHITE, a)
    rr(c, px + 22, py + 270, 176, 62, 10, (1.0, 0.96, 0.85), a, ORANGE, 2)
    text(c, "★ Prioridad", px + 32, py + 290, 13, INK, "l", True, a)
    text(c, "Portátil de Pablo", px + 32, py + 314, 13, INK, "l", False, a)
    ns = [(900, 250), (1050, 380), (900, 500)]
    for k, nd in enumerate(ns):
        node(c, nd[0], nd[1], 1.1, "main" if k == 0 else "sat", a, T)
        mlink(c, (px + 215, py + 100 + k * 54), (nd[0] - 28, nd[1]), T, a * (0.0 if (k == 1 and ap(tt, 3.0, 0.3) > 0.5) else 1), PURPLE, 1, 2.5)
    pill(c, 780, 560, "Todo desde un único sitio", BLUE, a, 22)
    cx = lerp(px + 280, px + 170, ap(tt, 2.5, 0.5))
    cy = lerp(py + 380, py + 154, ap(tt, 2.5, 0.5))
    if tt > 2.4:
        poly(c, [(cx, cy), (cx + 14, cy + 20), (cx + 6, cy + 18), (cx, cy + 28)], INK, a)


ADVS = [("Mayor cobertura", adv1), ("Gestión inteligente de los nodos", adv2), ("Una única red", adv3),
        ("Mejor distribución de dispositivos", adv4), ("Posibilidad de ampliar la cobertura", adv5), ("Gestión centralizada", adv6)]


def make_panel_scene(items, kind, color, first_cue=1):
    def draw(c, q):
        T = q.T
        card(c, 350, 90, 880, 500, 1, (0.99, 0.995, 1.0))
        n = len(items)
        k = -1
        for i in range(n):
            if q.has(first_cue + i):
                k = i
        if k < 0:
            pill(c, 790, 340, "VENTAJAS" if kind == "ventaja" else "DESVENTAJAS", color, q.ap(0, 0.8), 40)
            return
        nm, fn = items[k]
        tt = q.at(first_cue + k)
        a = ap(tt, 0.0, 0.6)
        pill(c, 440, 126, f"{kind.upper()} {k + 1}", color, 1, 21)
        text(c, nm, 530, 126, 28, INK, "l", True, a)
        c.save(); c.rectangle(360, 150, 860, 430); c.clip()
        fn(c, tt, T, a)
        c.restore()
        for i in range(n):
            circ(c, 790 + (i - (n - 1) / 2) * 26, 570, 7, color if i <= k else LGRAY, 1)
    return draw


ADV = dict(id="b4_ventajas", chip="BLOQUE 4 · VENTAJAS Y DESVENTAJAS", lead=0.9,
           segs=["Vamos con las ventajas de una red mesh. Son seis, y cada una tendrá su pequeña animación.",
                 "Primera ventaja: mayor cobertura. Al repartir varios nodos por la casa, la señal llega a zonas que un solo rúter no alcanza, sobre todo las más alejadas del módem de la operadora.",
                 "Segunda: gestión inteligente de los nodos. La red toma decisiones automáticas y en tiempo real para que cada dispositivo tenga la mejor conexión posible.",
                 "Tercera: una única red. Todo funciona con un solo nombre y una sola contraseña, así que tu móvil ve una red única por toda la casa.",
                 "Cuarta: mejor distribución de los dispositivos. La red reparte los dispositivos entre los nodos, en lugar de amontonarlos todos en el mismo punto.",
                 "Quinta: posibilidad de ampliar la cobertura. Si la casa es grande, o si más adelante necesitas llegar más lejos, en muchos sistemas puedes añadir más nodos.",
                 "Y sexta: gestión centralizada. Puedes controlar la red desde un único sitio, por ejemplo, para priorizar un dispositivo, en lugar de configurar cada aparato por separado.",
                 "El artículo destaca además algunos detalles prácticos: los dispositivos mesh suelen ser pequeños, discretos y más sencillos de configurar.",
                 "Esas son las ventajas. Pero ninguna tecnología es perfecta, así que veamos ahora los inconvenientes."],
           draw=make_panel_scene(ADVS, "ventaja", GREEN),
           point=[(0, 0.5, 790, 340), (8, 0, None, None)])


def dis1(c, tt, T, a):
    def stack(x, n, col, base=480):
        for k in range(n):
            t = ap(tt, 0.6 + 0.35 * k, 0.4)
            y = base - k * 26 - (1 - t) * 160
            ell(c, x, y + 10, 52, 17, mix(col, (0, 0, 0), 0.3), a * t)
            rr(c, x - 52, y - 4, 104, 14, 0, mix(col, (0, 0, 0), 0.3), a * t)
            ell(c, x, y - 4, 52, 17, col, a * t)
            text(c, "€", x, y - 4, 17, WHITE, "c", True, a * t)
    stack(580, 2, ORANGE)
    stack(980, 5, RED)
    router(c, 540, 270, 0.7, a, T)
    repeater(c, 640, 275, 0.6, a, T)
    node(c, 960, 265, 1.0, "main", a, T)
    node(c, 1020, 270, 0.8, "sat", a, T)
    text(c, "Rúter neutro + repetidores", 580, 545, 18, INK, "c", True, a)
    text(c, "Sistema mesh", 980, 545, 18, INK, "c", True, a)
    text(c, "normalmente más caro · depende de cada modelo", 780, 190, 19, INK, "c", False, a)


def dis2(c, tt, T, a):
    p = ap(tt, 4.0, 1.0)
    strip(c, 400, 250, 760, 3, 170, a, None, ["Salón", "Pasillo", "Dormitorio"])
    xa = lerp(700, 480, p)
    xb = lerp(760, 1040, p)
    node(c, xa, 330, 0.9, "main", a, T)
    node(c, xb, 330, 0.9, "sat", a, T)
    ph = (730, 390) if p < 0.5 else (780, 390)
    phone(c, *ph, 1.1, a, 3)
    if p < 0.5:
        sw = int(tt * 3) % 2
        tgt = (xa, 330) if sw else (xb, 330)
        line(c, ph[0], ph[1] - 28, tgt[0], tgt[1] + 24, ORANGE, 3, a)
        text(c, "¿a cuál me conecto?", 730, 460, 19, RED, "c", True, a)
        text(c, "?", 730, 290, 40, RED, "c", True, a * (0.5 + 0.5 * math.sin(tt * 8)))
        pill(c, 780, 520, "Mal colocados: saltos y pequeños cortes", RED, a, 20)
    else:
        line(c, ph[0], ph[1] - 28, 780, 330 + 24, GREEN, 4, a)
        check(c, 830, 420, 18, a * p)
        pill(c, 780, 520, "Bien repartidos: solución tan fácil como cambiarlos de sitio", GREEN, a, 19)


def dis3(c, tt, T, a):
    A, B = (520, 350), (1040, 350)
    node(c, *A, 1.3, "main", a, T)
    node(c, *B, 1.3, "sat", a, T)
    rr(c, 755, 200, 50, 300, 0, (0.7, 0.4, 0.32), a, (0.45, 0.25, 0.2), 3)
    for r_ in range(10):
        line(c, 755, 215 + r_ * 30, 805, 215 + r_ * 30, (0.45, 0.25, 0.2), 2, a)
    for k in range(3):
        u = (tt * 0.4 + k / 3) % 1
        c.save(); c.rectangle(380, 160, 375, 400); c.clip()
        c.new_path(); c.arc(A[0], A[1], 40 + u * 330, -0.9, 0.9); setc(c, BLUE, a * (1 - u)); c.set_line_width(4); c.stroke(); c.restore()
        c.save(); c.rectangle(805, 160, 400, 400); c.clip()
        c.new_path(); c.arc(A[0], A[1], 40 + u * 330, -0.9, 0.9); setc(c, BLUE, a * (1 - u) * 0.15); c.set_line_width(4); c.stroke(); c.restore()
    wifi_icon(c, B[0], B[1] - 70, 1.3, 1, ORANGE, a)
    tag(c, 780, 170, "Muro grueso", RED, a, 22)
    tag(c, 780, 540, "Limita el alcance de la señal", ORANGE, a, 20)


def dis4(c, tt, T, a):
    N = (780, 350)
    node(c, *N, 1.4, "main", a, T)
    waves(c, N[0], N[1], T, BLUE, 140, a, n=3, lw=3)
    srcs = [(520, 440, "Microondas"), (1040, 440, "Otras redes"), (780, 170, "Otros aparatos")]
    for k, (x, y, nm) in enumerate(srcs):
        rr(c, x - 38, y - 24, 76, 48, 8, (0.82, 0.84, 0.9), a, GRAY, 2)
        text(c, nm, x, y + 40, 15, INK, "c", True, a)
        for j in range(6):
            u = (tt * 0.8 + j * 0.17 + k * 0.3) % 1
            px, py = lerp(x, N[0], u), lerp(y, N[1], u)
            pxs = px + 10 * math.sin(u * 30)
            circ(c, pxs, py, 4, PINK, a * (1 - u))
        pass
    flick = 0.35 + 0.65 * (math.sin(tt * 9) > -0.2)
    phone(c, 780, 540, 1.1, a, 2)
    line(c, 780, 510, 780, 395, ORANGE, 4, a * flick, [8, 6])
    wifi_icon(c, 880, 545, 1.2, 1 + int(tt * 3) % 2, RED, a)
    tag(c, 780, 120, "Interferencias externas", PINK, a, 22)


def dis5(c, tt, T, a):
    specs = [("Modelo A", 0, [1, 1, 0]), ("Modelo B", 1, [1, 0, 1]), ("Modelo C", 2, [0, 1, 1])]
    for k, (nm, shape, marks) in enumerate(specs):
        x = 540 + k * 240
        t = ap(tt, 0.5 + 0.4 * k, 0.6)
        if shape == 0:
            node(c, x, 280, 1.2, "sat", a * t, T)
        elif shape == 1:
            ell(c, x, 310, 44, 18, (0.86, 0.88, 0.94), a * t)
            rr(c, x - 44, 280, 88, 30, 14, (0.97, 0.98, 1), a * t, (0.55, 0.6, 0.72), 3)
            ell(c, x, 280, 44, 14, (0.97, 0.98, 1), a * t)
            ell(c, x, 280, 20, 5, TEAL, a * t)
        else:
            iso_box(c, -20, -20, 0, 40, 40, 40, (0.97, 0.98, 1), a=a * t, ox=x, oy=290, k=1.2, stroke=(0.55, 0.6, 0.72))
        text(c, nm, x, 380, 19, INK, "c", True, a * t)
        for j, lab in enumerate(("Funciones", "Alcance", "Gestión")):
            y = 420 + j * 34
            text(c, lab, x - 48, y, 14, INK, "l", False, a * t)
            (check if marks[j] else cross)(c, x + 62, y, 11, a * t, GREEN if marks[j] else GRAY)
    text(c, "?", 780, 180, 56, ORANGE, "c", True, a * ap(tt, 1.8, 0.5))
    tag(c, 780, 150, "No todos funcionan igual", ORANGE, a, 22)
    text(c, "Cada fabricante y cada modelo tiene sus propias características", 780, 565, 18, INK, "c", False, a)


DISS = [("Precio normalmente superior", dis1), ("Hay que colocar bien los nodos", dis2), ("Las paredes gruesas perjudican", dis3),
        ("Las interferencias afectan al rendimiento", dis4), ("No todos los sistemas funcionan igual", dis5)]


def make_dis_draw():
    base = make_panel_scene(DISS, "desventaja", RED)
    # cues: 1=precio, 2=colocación(+3), 4=paredes, 5=interf, 6=no iguales
    cmap = [1, 2, 4, 5, 6]

    def draw(c, q):
        card(c, 350, 90, 880, 500, 1, (0.99, 0.995, 1.0))
        T = q.T
        k = -1
        for i, cu in enumerate(cmap):
            if q.has(cu):
                k = i
        if k < 0:
            pill(c, 790, 340, "DESVENTAJAS", RED, q.ap(0, 0.8), 40)
            return
        nm, fn = DISS[k]
        tt = q.at(cmap[k])
        a = ap(tt, 0.0, 0.6)
        pill(c, 460, 126, f"DESVENTAJA {k + 1}", RED, 1, 21)
        text(c, nm, 590, 126, 26, INK, "l", True, a)
        c.save(); c.rectangle(360, 150, 860, 430); c.clip()
        fn(c, tt, T, a)
        c.restore()
        for i in range(5):
            circ(c, 790 + (i - 2) * 26, 570, 7, RED if i <= k else LGRAY, 1)
    return draw


DIS = dict(id="b4_desventajas", chip="BLOQUE 4 · VENTAJAS Y DESVENTAJAS", lead=0.9,
           segs=["Toca hablar de las desventajas. Son cinco, y es importante conocerlas antes de comprar nada.",
                 "Primera: el precio. Normalmente, los dispositivos mesh son más caros que un rúter neutro, o que comprar un rúter junto con repetidores. Eso sí, depende siempre de cada modelo y de sus características.",
                 "Segunda: necesitas colocar bien los nodos. Si están mal distribuidos, puede haber puntos de la casa donde la red no sepa exactamente a qué satélite enviarte.",
                 "Esa indecisión puede provocar pequeños cortes, o saltos continuos entre nodos, que acaban perjudicando la conexión. La solución suele ser tan fácil como cambiarlos de sitio.",
                 "Tercera: las paredes gruesas. Los muros muy gruesos pueden limitar el alcance de la red.",
                 "Cuarta: las interferencias. Algunos tipos de ondas electromagnéticas y otras interferencias externas pueden afectar al rendimiento y a la comunicación entre los nodos.",
                 "Y quinta: no todos los sistemas mesh funcionan igual. Cada fabricante y cada modelo tiene sus propias características, así que conviene informarse bien antes de elegir.",
                 "El artículo recuerda que estos problemas no suelen darse muy a menudo, y que, en general, las ventajas son más que las desventajas. Pero lo importante es que tú lo sepas."],
           draw=make_dis_draw(), point=[(0, 0.5, 790, 340), (7, 0, None, None)])


# ================================================================= BLOQUE 5
B5T = block_title(5, ["El repetidor WiFi"], "Una solución más sencilla y más económica",
                  "Bloque cinco. El repetidor WiFi.", ic_rep)

REP1 = (668, 300)
REP_FAR = (1080, 300)


def d_rep(c, q):
    T = q.T
    house(c, 1)
    cover(c, *MAIN, 190, BLUE, 0.9)
    pfar = q.ap(5, 0.9) * (1 - q.ap(6, 0.9))
    pmid = 1 - ap(T, q.cues[5], 0.9) + q.ap(6, 0.9)
    pmid = clamp(pmid)
    rp = (lerp(REP1[0], REP_FAR[0], ap(T, q.cues[5] + 0.5, 1.2) * (1 - q.ap(6, 1.2))), REP1[1])
    far = ap(T, q.cues[5] + 0.5, 1.2) * (1 - q.ap(6, 1.2))
    router(c, MAIN[0], MAIN[1], 1.2, 1, T)
    if q.ap(0, 0.8) > 0 and not q.has(1):
        label(c, MAIN[0], MAIN[1] - 52, "Rúter", BLUE, q.ap(0, 0.8), 19, 690, 400)
    ra = q.ap(1, 0.8)
    if ra > 0:
        e = 0.9 + 0.1 * far
        cover(c, rp[0], rp[1], 150, ORANGE, ra * (1 - 0.65 * far) * q.ap(3, 0.9))
        waves(c, rp[0], rp[1] - 10, T, ORANGE, 150, q.ap(3, 0.9) * (1 - 0.6 * far), n=3, lw=4, speed=0.3)
        repeater(c, rp[0], rp[1], 1.0, ra, T)
        outlet(c, rp[0], rp[1] + 40, ra)
        lv = 3 if far < 0.4 else 1
        wifi_icon(c, rp[0] + 40, rp[1] - 20, 1.0, lv, GREEN if lv == 3 else RED, ra)
        if q.has(1) and not q.has(2):
            label(c, rp[0], rp[1] - 35, "Repetidor", ORANGE, ra, 19, 668, 150)
    d = q.ap(2, 0.8) * (1 - q.ap(3, 0.8))
    if d > 0:
        arrow(c, MAIN[0] + 10, MAIN[1] - 50, rp[0] + 10, rp[1] + 40, d, BLUE, 5)
        tag(c, 760, 380, "1 · Recibe la señal del rúter", BLUE, d, 18)
    e = q.ap(3, 0.8) * (1 - q.ap(4, 0.8))
    if e > 0:
        tag(c, 570, 340, "2 · La amplifica y la vuelve a emitir", ORANGE, e, 18)
    if q.has(4):
        a = q.ap(4, 0.8)
        lucia(c, T, "happy" if far < 0.5 else "sad", a)
        phone(c, 535, 190, 1.3, a, 3 if far < 0.5 else 1)
    if q.has(5) and q.has(5, 0.5):
        a = q.ap(5, 0.8, 1.0) * (1 - q.ap(6, 0.6))
        tag(c, 1000, 380, "Entra señal débil → sale señal débil", RED, a, 17)
    if q.has(6):
        a = q.ap(6, 0.8, 1.0)
        tag(c, 700, 170, "Punto intermedio: ni muy cerca, ni muy lejos", GREEN, a, 17)
        check(c, REP1[0] + 70, REP1[1] - 30, 17, a)


REP = dict(id="b5_repetidor", chip="BLOQUE 5 · EL REPETIDOR WIFI", lead=0.9,
           segs=["Ahora vamos con el repetidor WiFi, una solución mucho más sencilla. ¿Qué es?",
                 "Un repetidor es un pequeño aparato que se enchufa a la corriente, y sirve para que tu WiFi llegue más lejos.",
                 "Funciona en dos pasos. Primero, recibe la señal WiFi del rúter, como si fuera un dispositivo más.",
                 "Segundo, la amplifica y la vuelve a emitir, como si fuera un eco, para que llegue más lejos.",
                 "Así consigue que la cobertura se extienda hacia habitaciones a las que el rúter no llegaba bien, como el dormitorio de Lucía.",
                 "Pero hay un detalle clave: el repetidor depende de la señal que recibe. Si lo colocas demasiado lejos y le llega una señal débil, solo podrá repetir una señal débil.",
                 "Por eso conviene colocarlo en un punto intermedio, donde todavía reciba buena señal del rúter. Ni demasiado cerca, que no aporta nada, ni demasiado lejos."],
           cam=[(1, 0.0, 700, 340, 1.0)],
           point=[(0, 0.5, 690, 470), (1, 0.5, 668, 300), (2, 0.5, 700, 400), (3, 0.5, 668, 280), (4, 0.5, 480, 240),
                  (5, 1.5, 1080, 300), (6, 0.8, 668, 300), (6, 8, None, None)],
           draw=d_rep)


def d_repvs(c, q):
    T = q.T
    panels = [(340, "REPETIDORES", ORANGE, False), (790, "RED MESH", TEAL, True)]
    fail = q.ap(2, 0.8)
    for (x0, title, col, mesh) in panels:
        card(c, x0, 90, 440, 440, 1, (0.99, 0.995, 1.0), col)
        pill(c, x0 + 220, 120, title, col, 1, 20)
        R = (x0 + 70, 300)
        U1, U2 = (x0 + 250, 210), (x0 + 250, 400)
        # coberturas
        c.save(); c.rectangle(x0 + 5, 150, 430, 370); c.clip()
        g = cairo.RadialGradient(*U1, 0, *U1, 110)
        g.add_color_stop_rgba(0, col[0], col[1], col[2], 0.35); g.add_color_stop_rgba(1, col[0], col[1], col[2], 0)
        c.set_source(g); c.arc(U1[0], U1[1], 110, 0, 7); c.fill()
        g2 = cairo.RadialGradient(*U2, 0, *U2, 110)
        al = 0.35 * (1 - fail)
        g2.add_color_stop_rgba(0, col[0], col[1], col[2], al); g2.add_color_stop_rgba(1, col[0], col[1], col[2], 0)
        c.set_source(g2); c.arc(U2[0], U2[1], 110, 0, 7); c.fill()
        if fail > 0:
            g3 = cairo.RadialGradient(*U2, 0, *U2, 110)
            g3.add_color_stop_rgba(0, 0.15, 0.15, 0.2, 0.45 * fail); g3.add_color_stop_rgba(1, 0.15, 0.15, 0.2, 0)
            c.set_source(g3); c.arc(U2[0], U2[1], 110, 0, 7); c.fill()
        c.restore()
        router(c, R[0], R[1], 0.7, 1, T) if not mesh else node(c, R[0], R[1], 1.0, "main", 1, T)
        for U, k in ((U1, 0), (U2, 1)):
            if mesh:
                node(c, U[0], U[1], 1.0, "sat", 1 - 0.55 * (fail if k else 0), T)
            else:
                repeater(c, U[0], U[1], 0.85, 1 - 0.55 * (fail if k else 0), T, ok=not (k and fail > 0.5))
        # enlaces
        if mesh:
            for p1, p2, bad in ((R, U1, 0), (R, U2, 1), (U1, U2, 1)):
                mlink(c, p1, p2, T, 1 - (fail if bad and p2 == U2 and (p1 == U1 or True) else 0) * 0.0 if not (bad and fail > 0.5 and (p2 == U2)) else 0.0, PURPLE, 1, 3)
        else:
            for U in (U1, U2):
                line(c, R[0] + 30, R[1], U[0] - 25, U[1], GRAY, 2.5, 0.8, [6, 6])
            if q.has(1):
                a = q.ap(1, 0.8)
                cross(c, x0 + 250, 305, 15, a)
                tag(c, x0 + 250, 335, "no se comunican", RED, a, 14)
        # móvil en la zona 2
        phone(c, U2[0] + 70, U2[1] + 40, 1.0, 1, 3 if (mesh or fail < 0.5) else 0, bad=(not mesh and fail > 0.5), T=T)
        if mesh and fail > 0.5:
            mlink(c, (U2[0] + 70, U2[1] + 12), (U1[0] + 10, U1[1] + 28), T, 1, GREEN, 2, 3)
            tag(c, x0 + 220, 470, "Redirigido: sigue conectado", GREEN, fail, 16)
            check(c, U2[0] + 110, U2[1] + 30, 14, fail)
        if not mesh and fail > 0.5:
            tag(c, x0 + 220, 470, "Zona oscura sin conexión", RED, fail, 16)
        if q.has(0) and not q.has(1) and not mesh:
            tag(c, x0 + 220, 470, "Cada uno con su propia señal", ORANGE, q.ap(0, 0.8), 16)
        if q.has(1) and not q.has(2) and mesh:
            tag(c, x0 + 220, 470, "Todos forman un solo conjunto", TEAL, q.ap(1, 0.8), 16)
    if q.has(3):
        a = q.ap(3, 0.8)
        tag(c, 560, 560, "Económico · básico · sin gestión automática", ORANGE, a, 17)
        tag(c, 1010, 560, "Gestión inteligente · más caro", TEAL, a, 17)


REPVS = dict(id="b5_comparativa", chip="BLOQUE 5 · EL REPETIDOR WIFI", lead=0.9,
             segs=["¿En qué se diferencia el repetidor de una red mesh? El artículo lo explica muy bien. Es verdad que un repetidor hace algo parecido: recibe la señal de tu rúter y la amplifica para que llegue más lejos.",
                   "Pero cada repetidor tiene su propia señal. Y si tienes varios, no se comunican entre sí.",
                   "Eso tiene una consecuencia importante. Si uno falla, se crea una zona oscura sin conexión, y tu red WiFi ni siquiera intentará cubrirla con otros repetidores cercanos. En una red mesh, en cambio, los demás nodos asumen el trabajo.",
                   "Los repetidores son soluciones mucho más económicas, eso es verdad. Pero también son una alternativa mucho más básica: no ofrecen una gestión automática de la red, ni te permiten configurar preferencias.",
                   "Simplemente amplifican la señal que les llega, y ya está. No se comportan como un todo con el rúter, como sí hace una red mesh.",
                   "En resumen, sus limitaciones: dependen de una buena señal de entrada, cada uno va por su cuenta, no hay gestión inteligente, y si uno falla, aparece una zona sin cobertura."],
             point=[(0, 0.5, 560, 300), (1, 0.5, 590, 305), (2, 1.0, 560, 400), (3, 0.5, 560, 560), (3, 6.0, 1010, 560), (4, 0.5, 560, 300), (5, 0.5, 560, 470), (5, 7, None, None)],
             draw=d_repvs)


# ================================================================= BLOQUE 6
B6T = block_title(6, ["Los dispositivos PLC"], "Internet por los cables eléctricos de casa",
                  "Bloque seis. Los dispositivos PLC.", ic_plc)

ROUTER_PLC = (960, 440)
P1 = (860, 384)   # salón (colgado de la pared, invertido)
P2 = (520, 290)   # dormitorio
WIRE_Y = 340


def plc_down(c, x, y, a=1.0, T=0, eth=True):
    c.save(); c.translate(x, y); c.scale(1, -1)
    plc(c, 0, 0, 1.0, a, T, eth=eth)
    c.restore()


def wiring(c, a=1.0, x1=380, x2=1200):
    line(c, x1, WIRE_Y, x2, WIRE_Y, (0.85, 0.65, 0.1), 7, a)
    line(c, x1, WIRE_Y, x2, WIRE_Y, YELLOW, 3.5, a)
    for xo in (1080, 700, 400):
        pass


def d_plc(c, q):
    T = q.T
    house(c, 1)
    ca = q.ap(1, 0.9)
    wiring(c, ca)
    router(c, *ROUTER_PLC, 1.1, 1, T)
    # primer adaptador
    a1 = q.ap(2, 0.8)
    if a1 > 0:
        outlet(c, P1[0], 349, a1)
        plc_down(c, P1[0], P1[1], a1, T)
        line(c, ROUTER_PLC[0] - 30, ROUTER_PLC[1] + 8, P1[0] + 20, P1[1] + 30, BLUE, 5, a1)
        if not q.has(3):
            tag(c, 790, 430, "Cable de red al rúter", BLUE, a1, 16)
            label(c, P1[0] - 30, P1[1] + 10, "Adaptador 1", PURPLE, a1, 18, 830, 300) if False else tag(c, 860, 470, "Adaptador 1", PURPLE, a1, 18)
    a2 = q.ap(3, 0.8)
    if a2 > 0:
        outlet(c, P2[0], 332, a2)
        plc(c, P2[0], P2[1], 1.0, a2, T, wifi=True)
        tag(c, 520, 235, "Adaptador 2", PURPLE, a2, 18) if not q.has(4) else None
    # datos
    d = q.ap(5, 0.9)
    path = [(ROUTER_PLC[0] - 30, ROUTER_PLC[1] + 8), (P1[0] + 20, P1[1] + 30), (P1[0], 352), (P1[0], WIRE_Y), (P2[0], WIRE_Y), (P2[0], 332), (P2[0], 280)]
    if d > 0:
        flow(c, path, T, ORANGE, d, n=7, speed=0.18, r=7)
    if q.has(4) and not q.has(7):
        a = q.ap(4, 0.8)
        tag(c, 780, 365, "Cableado eléctrico de las paredes", (0.8, 0.6, 0.0), a, 18)
    if q.has(7):
        a = q.ap(7, 0.8)
        waves(c, P2[0], P2[1] - 10, T, PURPLE, 110, a, n=3, lw=4)
        lucia(c, T, "happy", a)
        phone(c, 535, 190, 1.3, a, 3) if False else None
        mlink(c, (P2[0] - 20, P2[1] - 20), (LUCIA_POS[0] + 30, LUCIA_POS[1] - 60), T, a, PURPLE, 1, 2.5)


PLC = dict(id="b6_plc", chip="BLOQUE 6 · LOS DISPOSITIVOS PLC", lead=0.9,
           segs=["Llegamos a los dispositivos PLC. Las siglas PLC vienen del inglés Power Line Communications, que significa comunicación por línea eléctrica.",
                 "El nombre ya nos da una pista: estos dispositivos usan el cableado eléctrico de tu casa para transportar la conexión a Internet.",
                 "Un sistema PLC necesita, como mínimo, dos aparatos. El primero se conecta con un cable de red al rúter de la operadora, y se enchufa a la pared.",
                 "El segundo se enchufa a otro enchufe de la casa, en la habitación donde necesitas Internet. Por ejemplo, en el dormitorio de Lucía.",
                 "Entre los dos aparatos, la información viaja por el cableado eléctrico que ya existe dentro de las paredes. No hace falta tender cables nuevos.",
                 "Mira el recorrido de los datos: salen del rúter, entran por el primer adaptador, viajan por los cables de la pared, y salen por el segundo adaptador, en la habitación de destino.",
                 "En el artículo se describe como un dispositivo conectado al módem o rúter, que envía la conexión a sus satélites. La diferencia es que esa conexión se envía por el cableado eléctrico.",
                 "Y el segundo adaptador, el de la habitación, ofrece entonces la conexión a tus dispositivos, así que Lucía ya puede ver su vídeo."],
           cam=[(2, 0.0, 860, 400, 1.7), (3, 0.0, 520, 310, 1.7), (4, 0.0, 700, 340, 1.0), (5, 6.0, 700, 340, 1.0)],
           point=[(0, 1.5, 780, 340), (1, 0.5, 700, 340), (2, 0.5, 860, 384), (3, 0.5, 520, 290), (4, 0.8, 700, 340), (5, 0.5, 960, 440),
                  (5, 4.5, 520, 290), (6, 0.5, 700, 340), (7, 0.5, 520, 290), (7, 7, None, None)],
           draw=d_plc)


def d_plcx(c, q):
    T = q.T
    # parte 1: factores
    a1 = q.ap(0, 0.8) * (1 - q.ap(3, 0.8))
    if a1 > 0.01:
        plc(c, 440, 330, 1.5, a1, T, eth=True)
        plc(c, 1130, 330, 1.5, a1, T, wifi=True)
        line(c, 480, 395, 1090, 395, (0.85, 0.65, 0.1), 8, a1)
        line(c, 480, 395, 1090, 395, YELLOW, 4, a1)
        flow(c, [(480, 395), (1090, 395)], T, ORANGE, a1, n=6, speed=0.2, r=6)
        # ruido
        if q.has(2):
            n = q.ap(2, 0.8)
            for k, x in enumerate((640, 780, 920)):
                pts = [(x - 24, 330), (x - 8, 350), (x + 4, 322), (x + 16, 352), (x + 28, 330)]
                poly(c, pts, None, a1 * n, PINK, 4, close=False)
                circ(c, x, 300, 24, PINK, 0.2 * a1 * n)
            tag(c, 780, 270, "Ruido eléctrico", PINK, a1 * n, 17)
        b = q.ap(1, 0.8)
        pill(c, 780, 150, "Lo más directa y limpia posible", GREEN, a1 * q.ap(1, 0.8), 24)
        if q.has(0) and not q.has(1):
            pill(c, 780, 150, "Depende de la instalación eléctrica", ORANGE, a1, 24)
        for k, (txt, col) in enumerate((("Estado del cableado", BLUE), ("Distancia por los cables", TEAL), ("Aparatos que meten ruido", PINK))):
            a = q.ap(2, 0.7, 0.5 * k) * a1
            tag(c, 520 + k * 260, 480, txt, col, a, 17)
        text(c, "Orientación general: cada casa es un mundo", 780, 545, 17, (0.4, 0.45, 0.6), "c", False, a1 * q.ap(2, 0.7, 1.5))
    # parte 2: tipos
    b = q.ap(3, 0.9)
    if b > 0:
        for k, (x0, title, col) in enumerate(((345, "PLC con WiFi", PURPLE), (790, "PLC con Ethernet", BLUE))):
            card(c, x0, 90, 440, 480, b, (0.99, 0.995, 1.0), col)
            pill(c, x0 + 220, 120, title, col, b, 21)
        # WiFi
        plc(c, 460, 290, 1.5, b, T, wifi=True)
        waves(c, 460, 275, T, PURPLE, 120, b, n=3, lw=4, a0=-0.9, a1=0.9)
        phone(c, 640, 250, 1.3, b, 3)
        laptop(c, 640, 360, 1.1, b, 3)
        if q.has(3):
            tag(c, 565, 440, "Emite su propia WiFi", PURPLE, q.ap(3, 0.8), 17)
        if q.has(4):
            a = q.ap(4, 0.8)
            for k, (txt, ok) in enumerate((("Mismo nombre y contraseña: sí puede", 1), ("Forma un todo con el rúter", 0), ("Decide a qué nodo conectarte", 0), ("Gestión inteligente de la red", 0))):
                y = 485 + k * 21
                (check if ok else cross)(c, 380, y, 8, a, GREEN if ok else RED)
                text(c, txt, 398, y, 15, INK, "l", False, a)
        # Ethernet
        a = q.ap(5, 0.9)
        if a > 0:
            plc(c, 900, 290, 1.5, a, T, eth=True)
            line(c, 900, 322, 900, 380, BLUE, 6, a)
            line(c, 900, 380, 1010, 380, BLUE, 6, a)
            tv(c, 1070, 330, 1.2, a, 0)
            rr(c, 1020, 400, 70, 22, 6, (0.2, 0.22, 0.3), a)
            circ(c, 1040, 411, 5, ORANGE, a); circ(c, 1060, 411, 5, GREEN, a)
            tag(c, 1010, 450, "Televisión, consola u ordenador", BLUE, a, 14)
            tag(c, 1010, 490, "Conexión directa por cable", BLUE, a, 17)
        if q.has(6):
            a = q.ap(6, 0.8)
            tag(c, 1010, 535, "Hay modelos que combinan ambas", GRAY, a, 14)


PLCX = dict(id="b6_plc_tipos", chip="BLOQUE 6 · LOS DISPOSITIVOS PLC", lead=0.9,
            segs=["¿Qué factores pueden afectar al rendimiento de un PLC? Como depende del cableado eléctrico de la casa, el primero es, precisamente, el estado de esa instalación.",
                  "El artículo lo resume así: necesitas una conexión lo más directa y sin interferencias posible, para que no se pierda señal por el camino.",
                  "En general, también pueden influir el estado del cableado, la distancia que recorre la señal por los cables, y los aparatos eléctricos que generan ruido en la instalación. Esto es una orientación general: cada casa es un mundo.",
                  "Ahora, dos tipos de PLC. El primero es el PLC con WiFi: el adaptador de la habitación incluye un punto de acceso, que emite su propia red WiFi.",
                  "El artículo dice que a esa WiFi le puedes poner el mismo nombre y contraseña que a la de tu casa. Pero ojo: ese satélite no forma un todo con el rúter, ni decide a qué nodo conectarte, ni tiene opciones inteligentes de gestión de la red.",
                  "El segundo tipo es el PLC con conexión Ethernet. Este adaptador tiene un puerto, y conectas un dispositivo directamente con un cable de red. Es muy útil para una televisión, una consola o un ordenador de sobremesa.",
                  "Y existen aparatos que combinan ambas opciones, con puerto de red y WiFi, aunque conviene mirar las características de cada modelo."],
            point=[(0, 0.8, 780, 150), (1, 0.8, 780, 150), (2, 0.8, 780, 330), (3, 0.8, 460, 290), (4, 0.8, 560, 520), (5, 0.8, 900, 290),
                   (5, 6.0, 1070, 330), (6, 0.8, 1010, 535), (6, 6.5, None, None)],
            draw=d_plcx)


# ================================================================= BLOQUE 7
B7T = block_title(7, ["Comparación visual"], "Mesh · Repetidor · PLC",
                  "Bloque siete. Comparación visual entre las tres soluciones.", ic_cmp)

TROWS = [("Cómo transportan\nla conexión",
          ["Inalámbrica entre\nnodos y router", "Recibe la señal\nWiFi y la reemite", "Por el cableado\neléctrico de casa"]),
         ("Cómo distribuyen\nla señal",
          ["Varios nodos con\nla misma red (SSID)", "Una señal propia,\nampliada", "Un satélite con su\nWiFi o puerto Ethernet"]),
         ("Cómo se comunican\nlos dispositivos",
          ["Los nodos hablan entre\nsí y con el router", "No se comunican\nentre sí", "Adaptadores por cable\neléctrico, sin malla"]),
         ("Facilidad de\ninstalación",
          ["Sencilla; hay que\ncolocar bien los nodos", "Muy simple:\nse enchufa", "Se enchufa; depende de\nla instalación eléctrica"]),
         ("Gestión de\nla red",
          ["Centralizada e\ninteligente", "Ninguna\nautomática", "Sin gestión\ninteligente"]),
         ("Ventajas y\nlimitaciones",
          ["+ Cobertura y gestión\n– Precio, colocación", "+ Económico\n– Básico, zonas oscuras", "+ Usa cables existentes\n– Depende del cableado"])]


def d_table(c, q):
    T = q.T
    x0, y0 = 345, 84
    cw = [150, 247, 247, 247]
    ccol = [TEAL, ORANGE, PURPLE]
    hdr = ["WiFi MESH", "REPETIDOR", "PLC"]
    a = q.ap(0, 0.8)
    xs = [x0]
    for w in cw:
        xs.append(xs[-1] + w)
    # cabecera
    for k in range(3):
        x = xs[k + 1]
        rr(c, x + 3, y0, cw[k + 1] - 6, 80, 14, ccol[k], a)
        text(c, hdr[k], x + cw[k + 1] / 2 + 20, y0 + 40, 19, WHITE, "c", True, a)
        if k == 0: node(c, x + 40, y0 + 40, 0.5, "main", a, T)
        if k == 1: repeater(c, x + 40, y0 + 40, 0.5, a, T)
        if k == 2: plc(c, x + 40, y0 + 40, 0.5, a, T, wifi=True)
    for r, (lab, cells) in enumerate(TROWS):
        ra = q.ap(r + 1, 0.8)
        y = y0 + 88 + r * 70
        hl = ra * (1 - q.ap(r + 2, 0.5)) if r + 2 < len(q.cues) else ra
        rr(c, x0, y, sum(cw), 64, 12, (0.96, 0.975, 1.0), ra, ORANGE if hl > 0.5 else None, 3)
        ptext(c, lab.split("\n"), x0 + 8, y + 22, 15, INK, "l", True, ra, 1.2)
        for k, cell in enumerate(cells):
            ca = q.ap(r + 1, 0.7, 0.3 + 0.35 * k)
            ptext(c, cell.split("\n"), xs[k + 1] + cw[k + 1] / 2, y + 21, 17, INK, "c", False, ca, 1.22)
    if q.has(7):
        g = q.ap(7, 0.9)
        rr(c, xs[1] + 1, y0 - 4, cw[1] + 2, 88 + 6 * 70 + 6, 16, None, g, TEAL, 5)
        pill(c, xs[1] + cw[1] / 2, y0 + 88 + 6 * 70 + 24, "Todos trabajan juntos", TEAL, g, 18)


TABLE = dict(id="b7_comparativa", chip="BLOQUE 7 · COMPARACIÓN VISUAL", lead=0.9,
             segs=["Vamos a comparar las tres soluciones. Para ello usaremos una tabla que se irá construyendo poco a poco. No voy a dar números de velocidad, porque dependen de cada modelo y de cada casa. Nos fijaremos en cómo funciona cada una.",
                   "Primera fila: cómo transportan la conexión. La red mesh usa comunicación inalámbrica entre los nodos y el rúter, normalmente en bandas distintas a las de tus dispositivos. El repetidor recibe la señal WiFi y la vuelve a emitir. Y el PLC utiliza el cableado eléctrico.",
                   "Segunda fila: cómo distribuyen la señal. La red mesh reparte varios nodos que emiten la misma red. El repetidor emite una señal propia, ampliada. Y el PLC ofrece un satélite con su propia WiFi, o un puerto de red por cable.",
                   "Tercera fila: cómo se comunican los dispositivos. En la mesh, los nodos hablan entre sí y con el rúter. Los repetidores no se comunican entre sí. Y en el PLC, los adaptadores se comunican por el cable eléctrico, pero no forman una malla inteligente.",
                   "Cuarta fila: facilidad de instalación. La mesh suele ser sencilla de configurar, aunque hay que pensar bien dónde poner los nodos. El repetidor es muy simple: se enchufa y listo. El PLC también se enchufa, pero depende de cómo sea la instalación eléctrica.",
                   "Quinta fila: gestión de la red. La mesh ofrece una gestión centralizada e inteligente. El repetidor no ofrece ninguna gestión automática. Y el PLC tampoco decide a qué nodo te conectas, ni tiene opciones inteligentes.",
                   "Última fila: ventajas y limitaciones. Mesh: más cobertura y gestión inteligente, pero normalmente cuesta más y exige colocar bien los nodos. Repetidor: económico, pero básico, y con zonas oscuras si falla. PLC: aprovecha cables que ya existen, pero depende de la instalación eléctrica.",
                   "Fíjate en la idea de fondo: lo que distingue a la red mesh es que todos sus dispositivos trabajan juntos, como un único sistema inteligente. Los otros dos amplían la cobertura, pero cada uno va un poco por su cuenta."],
             point=[(0, 3.0, 800, 120), (1, 0.8, 600, 250), (2, 0.8, 600, 320), (3, 0.8, 600, 390), (4, 0.8, 600, 460),
                    (5, 0.8, 600, 530), (6, 0.8, 600, 600), (7, 0.8, 600, 300), (7, 12, None, None)],
             draw=d_table)


# ================================================================= BLOQUE 8
B8T = block_title(8, ["Ejemplo práctico"], "La casa de Lucía: tres soluciones",
                  "Bloque ocho. Ejemplo práctico: la casa de Lucía.", ic_house)


def d_example(c, q):
    T = q.T
    am = q.ap(2, 0.9) * (1 - q.ap(4, 0.9))
    ar = q.ap(4, 0.9) * (1 - q.ap(6, 0.9))
    ap_ = q.ap(6, 0.9) * (1 - q.ap(8, 0.9))
    house(c, 1)
    cv_router = (1 - clamp(am + ar + ap_)) * 0.9
    cover(c, *MAIN, 190, BLUE, cv_router + 0.0)
    # solución mesh
    if am > 0:
        for p, col, r_ in ((MAIN, BLUE, 190), (S_PAS, TEAL, 170), (S_DORM, TEAL, 170)):
            cover(c, *p, r_, col, am * q.ap(3, 0.9) if p != MAIN else am * 0.9)
        mlink(c, MAIN, S_PAS, T, am, PURPLE, 2, 3.5)
        mlink(c, S_PAS, S_DORM, T, am, PURPLE, 2, 3.5)
        mlink(c, MAIN, S_DORM, T, am * 0.8, PURPLE, 1, 3)
        node(c, *S_PAS, 1.2, "sat", am, T)
        node(c, *S_DORM, 1.2, "sat", am, T)
    node(c, *MAIN, 1.2, "main", am, T)
    router(c, *MAIN, 1.2, 1 - am, T)
    # solución repetidor
    if ar > 0:
        cover(c, *MAIN, 190, BLUE, ar * 0.9)
        cover(c, *REP1, 150, ORANGE, ar * q.ap(4, 1.2, 0.6))
        waves(c, REP1[0], REP1[1] - 10, T, ORANGE, 140, ar * q.ap(4, 0.9, 0.8), n=3, lw=4, speed=0.3)
        repeater(c, *REP1, 1.0, ar, T)
        outlet(c, REP1[0], REP1[1] + 40, ar)
        arrow(c, MAIN[0] + 10, MAIN[1] - 50, REP1[0] + 10, REP1[1] + 40, ar * q.ap(4, 0.8, 0.3) * (1 - q.ap(5, 0.5)), BLUE, 4)
    # solución PLC
    if ap_ > 0:
        cover(c, *MAIN, 190, BLUE, ap_ * 0.7)
        wiring(c, ap_, 520, 700)
        outlet(c, 650, 349, ap_)
        plc_down(c, 650, 387, ap_, T)
        line(c, MAIN[0] - 5, MAIN[1] - 14, 655, 417, BLUE, 4, ap_)
        outlet(c, P2[0], 332, ap_)
        plc(c, P2[0], P2[1], 1.0, ap_, T, wifi=True)
        flow(c, [(MAIN[0] - 5, MAIN[1] - 14), (655, 417), (650, 352), (650, WIRE_Y), (P2[0], WIRE_Y), (P2[0], 332), (P2[0], 280)], T, ORANGE, ap_, n=5, speed=0.2, r=6)
        waves(c, P2[0], P2[1] - 10, T, PURPLE, 100, ap_ * q.ap(6, 0.9, 1.0), n=3, lw=4)
    # Lucía
    sad = (not q.has(2)) or (q.has(8))
    happy = (am * q.ap(3, 0.9) > 0.3) or (ar * q.ap(5, 0.8) > 0.3) or (ap_ * q.ap(7, 0.8) > 0.3)
    if q.has(0):
        lucia(c, T, "happy" if happy and not q.has(8) else "sad" if not happy else "ok", q.ap(0, 0.8) * (1 - 0.0))
    if q.has(0) and not q.has(1):
        label(c, MAIN[0], MAIN[1] - 52, "Rúter de la operadora", BLUE, q.ap(0, 0.8), 17, 690, 400)
        tag(c, 480, 160, "Poca señal", RED, q.ap(0, 0.8, 1.0), 17)
    # cabecera
    for (cue, nxt, txt, col) in ((2, 4, "SOLUCIÓN 1 · INSTALAR UN SISTEMA MESH", TEAL), (4, 6, "SOLUCIÓN 2 · COLOCAR UN REPETIDOR", ORANGE), (6, 8, "SOLUCIÓN 3 · UTILIZAR UN PLC", PURPLE)):
        a = q.ap(cue, 0.7) * (1 - q.ap(nxt, 0.5))
        if a > 0.01:
            title_banner(c, txt, a, col, 64)
    # etiquetas explicativas
    notes = {3: [("Una sola red, varios puntos conectados", TEAL), ("Cambia de nodo automáticamente", TEAL), ("Más cara · colocar bien los nodos", ORANGE)],
             5: [("Más barato y sencillo", GREEN), ("Sin gestión inteligente", ORANGE), ("Depende de la señal que recibe", ORANGE)],
             7: [("Viaja por el cableado, no por el aire", PURPLE), ("Cable de red o WiFi del adaptador", PURPLE), ("Depende de la instalación eléctrica", ORANGE)]}
    for cue, items in notes.items():
        a = q.ap(cue, 0.8) * (1 - q.ap(cue + 1, 0.6))
        for k, (txt, col) in enumerate(items):
            tag(c, 1010, 200 + k * 46, txt, col, a * ap(T, q.cues[cue] + 1.0 + 2.0 * k, 0.6), 15)
    # resumen final
    f = q.ap(8, 0.9)
    if f > 0:
        rr(c, 335, 100, 900, 480, 24, (0.97, 0.98, 1.0), 0.97 * f, None)
        text(c, "¿Cuál elegir? Depende de la casa, del presupuesto y de lo que necesites", 785, 135, 23, INK, "c", True, f)
        items = [("MESH", TEAL, "Red única, inteligente\ny con buena cobertura", "node"), ("REPETIDOR", ORANGE, "Sencillo y económico\npara un caso puntual", "rep"),
                 ("PLC", PURPLE, "Útil cuando los muros\ncomplican el WiFi", "plc")]
        for k, (nm, col, desc, ic) in enumerate(items):
            a = q.ap(8, 0.8, 0.8 + 1.4 * k) * 1
            x = 490 + k * 290
            card(c, x - 130, 190, 260, 340, a, WHITE, col)
            pill(c, x, 220, nm, col, a, 20)
            if ic == "node":
                node(c, x, 330, 1.5, "main", a, T)
            elif ic == "rep":
                repeater(c, x, 330, 1.6, a, T)
            else:
                plc(c, x, 330, 1.6, a, T, wifi=True)
            ptext(c, desc.split("\n"), x, 450, 17, INK, "c", False, a)


EXAMPLE = dict(id="b8_ejemplo", chip="BLOQUE 8 · EJEMPLO PRÁCTICO", lead=0.9,
               segs=["Pongamos todo en práctica con un ejemplo. Esta es la casa de Lucía. El rúter de la operadora está en el salón. Y en su dormitorio, la señal es muy mala.",
                     "Lucía quiere ver series en su cuarto, pero el vídeo se corta constantemente. ¿Qué puede hacer? Te propongo tres soluciones, y vamos a ver qué cambia en cada una.",
                     "Solución uno: instalar un sistema mesh. Colocamos un nodo principal en el salón, conectado al módem, y dos satélites: uno en el pasillo y otro cerca del dormitorio.",
                     "¿Qué cambia? Ahora hay una sola red, con varios puntos de emisión que se comunican entre sí. El móvil de Lucía se conecta al nodo con mejor señal, y si se mueve por casa, cambia de nodo automáticamente. A cambio, suele ser la solución más cara, y hay que colocar bien los nodos.",
                     "Solución dos: colocar un repetidor. Lo enchufamos en el pasillo, en un punto donde todavía llegue buena señal del rúter. El repetidor recoge esa señal y la vuelve a emitir hacia el dormitorio.",
                     "¿Qué cambia? Es mucho más barato y sencillo, y la señal mejora en la habitación de Lucía. Pero no hay gestión inteligente: el repetidor tiene su propia señal, no se comunica con otros, y si el sitio no es bueno, mejorará poco.",
                     "Solución tres: usar un PLC. Conectamos un adaptador al rúter y a un enchufe del salón, y colocamos el segundo en un enchufe del dormitorio. La conexión viaja por el cableado eléctrico.",
                     "¿Qué cambia? Ya no dependemos del aire ni de los muros para llevar la conexión hasta el dormitorio, sino del cableado. Lucía puede usar la WiFi del adaptador, o conectar un aparato con cable de red. Eso sí: depende de la calidad de la instalación eléctrica, y esa WiFi no forma una malla.",
                     "¿Cuál es la mejor? Depende de la casa, del presupuesto y de lo que necesites. Si quieres una red única, inteligente y con buena cobertura, la mesh es la candidata. Si buscas algo sencillo y barato, un repetidor puede bastar. Y si los muros complican el WiFi, un PLC merece una oportunidad."],
               cam=[(0, 0.5, 480, 280, 1.5), (1, 0.0, 760, 340, 1.0)],
               point=[(0, 0.5, 690, 470), (0, 6, 430, 280), (1, 0.8, 540, 340), (2, 0.8, 690, 470), (2, 4.5, 800, 205), (2, 7, 575, 215),
                      (3, 0.8, 780, 340), (4, 0.8, 668, 300), (5, 0.8, 668, 300), (6, 0.8, 650, 384), (6, 6, 520, 290), (7, 0.8, 640, 340),
                      (8, 0.8, 785, 135), (8, 25, None, None)],
               draw=d_example)


# ================================================================= BLOQUE 9
B9T = block_title(9, ["Repaso y evaluación"], "Lo aprendido y un test de cinco preguntas",
                  "Bloque nueve. Repaso y evaluación. Ya casi hemos terminado.", ic_check)

RECAP = [
    ("WiFi MESH", TEAL, "node", [
        (1, ["Nodo principal + satélites", "Mismo SSID y contraseña"]),
        (2, ["Nodos conectados entre sí", "Elige el mejor nodo según:", "· distancia", "· potencia de la señal", "· saturación del nodo", "· dispositivos conectados"])]),
    ("REPETIDOR", ORANGE, "rep", [
        (4, ["Recibe la señal del rúter", "y la vuelve a emitir", "", "Más económico, pero básico", "", "Cada uno, su propia señal", "No se comunican entre sí", "", "Si falla: zona oscura"])]),
    ("PLC", PURPLE, "plc", [
        (5, ["Usa el cableado eléctrico", "de la casa", "", "Con WiFi o con Ethernet", "", "Depende de la instalación", "eléctrica", "", "No forma red inteligente"])]),
]


def d_recap(c, q):
    T = q.T
    for k, (nm, col, ic, groups) in enumerate(RECAP):
        x = 345 + k * 297
        a = q.ap(1 if k == 0 else 4 if k == 1 else 5, 0.8)
        card(c, x, 90, 285, 380, a, WHITE, col)
        rr(c, x, 90, 285, 62, 18, col, a)
        text(c, nm, x + 150, 121, 22, WHITE, "c", True, a)
        if ic == "node": node(c, x + 38, 122, 0.5, "main", a, T)
        if ic == "rep": repeater(c, x + 38, 122, 0.5, a, T)
        if ic == "plc": plc(c, x + 38, 122, 0.5, a, T, wifi=True)
        y = 188
        for (cue, lines) in groups:
            ga = q.ap(cue, 0.7)
            for ln in lines:
                text(c, ln, x + 20, y, 16.5, INK, "l", False, ga)
                y += 26 if ln else 12
            y += 12
    # ventajas / desventajas
    ga = q.ap(3, 0.8)
    if ga > 0:
        for k, (ttl, col, lines) in enumerate((("VENTAJAS", GREEN, ["Más cobertura · gestión inteligente ·", "red única · mejor reparto ·", "ampliable · gestión centralizada"]),
                                               ("DESVENTAJAS", RED, ["Precio · colocación de los nodos ·", "paredes gruesas · interferencias ·", "no todos los sistemas son iguales"]))):
            x = 345 + k * 450
            card(c, x, 485, 440, 108, ga, WHITE, col)
            text(c, ttl, x + 16, 505, 17, col, "l", True, ga)
            for i, ln in enumerate(lines):
                text(c, ln, x + 16, 530 + i * 23, 16, INK, "l", False, ga)
    if q.has(6):
        g = q.ap(6, 0.9)
        rr(c, 341, 86, 293, 388, 22, None, g, TEAL, 6)
        pill(c, 490, 478, "La única donde todos trabajan juntos", TEAL, g, 16)


RECAPS = dict(id="b9_repaso", chip="BLOQUE 9 · REPASO Y CONCLUSIÓN", lead=0.9,
              segs=["Hemos llegado al final de la clase. Vamos a hacer un repaso visual de todo lo que hemos aprendido.",
                    "Una red WiFi mesh es una red formada por varios dispositivos: un nodo principal, conectado al módem, y varios nodos secundarios o satélites, todos con el mismo SSID y la misma contraseña.",
                    "Los nodos se comunican entre sí y con el nodo principal, analizan el estado de la red, y eligen el mejor nodo para cada dispositivo, teniendo en cuenta la distancia, la potencia de la señal, la saturación y los dispositivos conectados.",
                    "Sus ventajas: más cobertura, gestión inteligente, una única red, mejor reparto de dispositivos, posibilidad de ampliar y gestión centralizada. Sus desventajas: el precio, la colocación, las paredes gruesas, las interferencias y las diferencias entre modelos.",
                    "Un repetidor recibe la señal del rúter y la vuelve a emitir. Es más económico, pero más básico: cada repetidor tiene su propia señal, no se comunican entre sí, y si uno falla se crea una zona oscura.",
                    "Un PLC usa el cableado eléctrico para llevar la conexión a otra habitación. Puede ofrecer WiFi o puerto Ethernet, pero depende de la instalación eléctrica y no forma una red inteligente.",
                    ("Y la diferencia fundamental: la mesh es la única de las tres en la que todos los dispositivos trabajan juntos, como una sola red inteligente.", 1.5)],
              point=[(1, 0.5, 490, 190), (1, 3.0, 490, 215), (2, 0.8, 490, 300), (3, 0.8, 560, 540), (3, 8.0, 1010, 540), (4, 0.8, 790, 260), (5, 0.8, 1090, 260),
                     (6, 0.8, 490, 478), (6, 8, None, None)],
              draw=d_recap)


def quiz(n, qlines, options, correct, segs, extra_draw=None):
    def draw(c, q):
        T = q.T
        card(c, 345, 84, 890, 510, 1, (0.99, 0.995, 1.0), ORANGE)
        pill(c, 470, 124, f"PREGUNTA {n} DE 5", ORANGE, 1, 22)
        ptext(c, qlines, 790, 190, 27, INK, "c", True, q.ap(0, 0.6), 1.28)
        rev = q.ap(2, 0.7)
        for k, (letter, txt) in enumerate(options):
            y = 285 + k * 88
            a = q.ap(0, 0.6, 1.0 + 0.5 * k)
            isc = (k == correct)
            fill = (0.97, 0.98, 1.0)
            border = LGRAY
            if rev > 0:
                if isc:
                    fill = mix((0.97, 0.98, 1.0), (0.82, 0.96, 0.86), rev); border = mix(LGRAY, GREEN, rev)
                else:
                    a *= 1 - 0.55 * rev
            rr(c, 390, y - 34, 800, 70, 16, fill, a, border, 3)
            circ(c, 435, y, 22, GREEN if (rev > 0.5 and isc) else [BLUE, TEAL, PURPLE][k], a)
            text(c, letter, 435, y, 22, WHITE, "c", True, a)
            text(c, txt, 475, y, 21, INK, "l", isc and rev > 0.5, a)
            if rev > 0.3 and isc:
                check(c, 1150, y, 20, rev)
        # cuenta atrás
        t0 = q.cues[1] + 1.8
        t1 = q.cues[2] - 0.4
        if q.has(1) and T < t1 + 0.2:
            fr = clamp((T - t0) / (t1 - t0))
            cx, cy = 1160, 130
            circ(c, cx, cy, 30, LGRAY, 1)
            c.new_path(); c.move_to(cx, cy); c.arc(cx, cy, 30, -math.pi / 2, -math.pi / 2 + 2 * math.pi * (1 - fr)); c.close_path(); setc(c, ORANGE, 1); c.fill()
            circ(c, cx, cy, 20, WHITE, 1)
            text(c, str(max(0, int(math.ceil((1 - fr) * (t1 - t0))))), cx, cy, 22, INK, "c", True, 1)
            text(c, "Piensa tu respuesta…", 1030, 130, 18, (0.4, 0.45, 0.6), "r", False, ap(T, q.cues[1], 0.6))
        if extra_draw:
            extra_draw(c, q)
    return dict(id=f"b9_test{n}", chip="BLOQUE 9 · TEST FINAL", lead=0.6, tail=1.2, draw=draw, segs=segs,
                point=[(2, 0.8, 440, 285 + correct * 88), (2, 7, None, None)])


TEST_INTRO = dict(id="b9_test_intro", chip="BLOQUE 9 · TEST FINAL", lead=0.8,
                  segs=["Y ahora, la parte de la clase que más gusta: el test final. Son cinco preguntas. Después de cada una te daré unos segundos para pensar, y luego te diré la respuesta correcta. ¡Prepárate!"],
                  draw=lambda c, q: (card(c, 345, 120, 890, 440, 1, WHITE, ORANGE),
                                     text(c, "TEST FINAL", 790, 230, 70, ORANGE, "c", True, q.ap(0, 0.8)),
                                     text(c, "5 preguntas · 3 opciones · 1 respuesta correcta", 790, 320, 26, INK, "c", False, q.ap(0, 0.8, 0.6)),
                                     [circ(c, 590 + k * 100, 440, 34, [BLUE, TEAL, PURPLE, ORANGE, GREEN][k], q.ap(0, 0.6, 1.0 + 0.4 * k)) for k in range(5)],
                                     [text(c, str(k + 1), 590 + k * 100, 440, 28, WHITE, "c", True, q.ap(0, 0.6, 1.0 + 0.4 * k)) for k in range(5)]))

T1 = quiz(1, ["¿Qué sistema crea una única red formada por un nodo principal", "y varios satélites que se comunican entre sí?"],
          [("A", "El repetidor WiFi"), ("B", "La red mesh"), ("C", "El PLC")], 1,
          ["Pregunta uno. ¿Qué sistema crea una única red formada por un nodo principal y varios satélites que se comunican entre sí? A, el repetidor WiFi. B, la red mesh. C, el PLC.",
           ("Tienes unos segundos para pensarlo.", 6.5),
           "La respuesta correcta es la B: la red mesh. Sus nodos forman una malla: se comunican con el nodo principal y también entre ellos."])
T2 = quiz(2, ["En una casa con varios repetidores, si uno de ellos falla,", "¿qué ocurre?"],
          [("A", "Los otros repetidores cubren esa zona automáticamente"), ("B", "Se crea una zona oscura sin conexión"), ("C", "La red se convierte en una red mesh")], 1,
          ["Pregunta dos. En una casa con varios repetidores, si uno de ellos falla, ¿qué ocurre? A, los otros repetidores cubren esa zona automáticamente. B, se crea una zona oscura sin conexión. C, la red se convierte en una red mesh.",
           ("Tienes unos segundos para pensarlo.", 6.5),
           "La respuesta correcta es la B. Los repetidores no se comunican entre sí, así que, si uno falla, queda una zona sin conexión y la red no intenta cubrirla con otros."])
T3 = quiz(3, ["¿Por dónde viaja la conexión entre los dos", "adaptadores de un sistema PLC?"],
          [("A", "Por el cableado eléctrico de la casa"), ("B", "Por ondas de radio entre nodos"), ("C", "Por un cable de fibra nuevo")], 0,
          ["Pregunta tres. ¿Por dónde viaja la conexión entre los dos adaptadores de un sistema PLC? A, por el cableado eléctrico de la casa. B, por ondas de radio entre nodos. C, por un cable de fibra nuevo.",
           ("Tienes unos segundos para pensarlo.", 6.5),
           "La respuesta correcta es la A. PLC significa comunicación por línea eléctrica: usa el cableado que ya existe dentro de las paredes."])
T4 = quiz(4, ["¿Qué comparten el nodo principal y los satélites", "de una red mesh?"],
          [("A", "El mismo SSID y la misma contraseña"), ("B", "Un nombre de red distinto cada uno"), ("C", "Ninguna contraseña")], 0,
          ["Pregunta cuatro. ¿Qué comparten el nodo principal y los satélites de una red mesh? A, el mismo SSID y la misma contraseña. B, un nombre de red distinto cada uno. C, ninguna contraseña.",
           ("Tienes unos segundos para pensarlo.", 6.5),
           "La respuesta correcta es la A. Por eso tu móvil ve una única red en toda la casa, y no tienes que cambiar de red al moverte."])
T5 = quiz(5, ["¿Qué factores puede tener en cuenta una red mesh", "para elegir el mejor nodo para un dispositivo?"],
          [("A", "El color de los nodos y la marca del móvil"), ("B", "Distancia, potencia de la señal, saturación y dispositivos conectados"), ("C", "La hora del día y la tarifa contratada")], 1,
          ["Pregunta cinco. ¿Qué factores puede tener en cuenta una red mesh para elegir el mejor nodo para un dispositivo? A, el color de los nodos y la marca del móvil. B, la distancia, la potencia de la señal, la saturación y los dispositivos conectados. C, la hora del día y la tarifa contratada.",
           ("Tienes unos segundos para pensarlo.", 6.5),
           "La respuesta correcta es la B. La red analiza el estado de cada nodo, y elige el que ofrece la mejor conexión para cada dispositivo."])


def d_close(c, q):
    T = q.T
    text(c, "¡Gracias por acompañarme!", 770, 110, 38, INK, "c", True, q.ap(2, 0.8))
    rows = [("WiFi MESH", TEAL, "Una red única, inteligente, con nodos que trabajan juntos"),
            ("REPETIDOR", ORANGE, "Amplifica la señal del rúter: sencillo y económico, pero básico"),
            ("PLC", PURPLE, "Lleva la conexión por el cableado eléctrico de la casa")]
    for k, (nm, col, tx) in enumerate(rows):
        a = q.ap(1, 0.8, 0.5 * k + 0.5)
        y = 200 + k * 62
        pill(c, 420, y, nm, col, a, 19)
        text(c, tx, 500, y, 19, INK, "l", False, a)
    a = q.ap(2, 0.9, 4.0)
    rr(c, 350, 395, 810, 90, 16, (0.93, 0.96, 1.0), a, BLUE, 2)
    text(c, "Fuente principal de la lección:", 755, 420, 17, BLUE, "c", True, a)
    text(c, "Xataka Basics · «Qué es una red Mesh, cómo funciona y en", 755, 445, 17, INK, "c", False, a)
    text(c, "qué se diferencian con un repetidor o PLC» (Yúbal Fernández)", 755, 468, 17, INK, "c", False, a)
    person(c, 1075, 632, 0.82, LUCIA, T, 0, hold="phone", face="happy", flip=True)
    person(c, 1180, 632, 0.82, PABLO, T + 1.3, 0, hold="laptop", face="happy", flip=True)


CLOSE = dict(id="cierre", bg="class", chip="CIERRE DE LA CLASE", wave=False, lead=0.8, tail=3.5,
             segs=["Si has acertado las cinco preguntas, enhorabuena: ya sabes qué es una red mesh, cómo funciona y en qué se diferencia de un repetidor y de un PLC. Y si has fallado alguna, no pasa nada: puedes volver a ver la parte que quieras de esta clase.",
                   "Recuerda las tres ideas básicas. La mesh forma una red única e inteligente. El repetidor amplifica la señal, pero cada uno va por su cuenta. Y el PLC usa el cableado eléctrico para llevar la conexión a otra habitación.",
                   "Esta lección se ha basado en un artículo de Xataka Basics. Muchas gracias por tu atención. Soy el profesor Marcos, y nos vemos en la próxima clase. ¡Hasta pronto!"],
             point=[(1, 0.8, 600, 200), (1, 5.0, 600, 262), (1, 10.0, 600, 324), (1, 14, None, None)],
             draw=d_close)

SCENES = [INTRO, B1T, WIFI, PROBLEM, B2T, MESHDEF, NODES, SSID, B3T, FLOW, SELECT, FAIL, WALK, B4T, ADV, DIS,
          B5T, REP, REPVS, B6T, PLC, PLCX, B7T, TABLE, B8T, EXAMPLE, B9T, RECAPS, TEST_INTRO, T1, T2, T3, T4, T5, CLOSE]
