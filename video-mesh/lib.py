# -*- coding: utf-8 -*-
"""Librería de dibujo vectorial (pycairo) para el vídeo educativo sobre redes Mesh."""
import math, cairo

W, H = 1280, 720
FONT = "Inter"

INK = (0.12, 0.16, 0.27)
BLUE = (0.15, 0.45, 0.95)
TEAL = (0.08, 0.68, 0.64)
ORANGE = (1.0, 0.58, 0.14)
RED = (0.91, 0.27, 0.30)
GREEN = (0.18, 0.74, 0.40)
PURPLE = (0.55, 0.40, 0.90)
YELLOW = (1.0, 0.80, 0.18)
GRAY = (0.62, 0.66, 0.74)
LGRAY = (0.88, 0.90, 0.94)
WHITE = (1, 1, 1)
PINK = (0.97, 0.45, 0.62)


def clamp(x, a=0.0, b=1.0):
    return a if x < a else b if x > b else x


def sm(x):
    x = clamp(x)
    return x * x * (3 - 2 * x)


def ap(T, t0, d=0.8):
    return sm((T - t0) / d)


def lerp(a, b, t):
    return a + (b - a) * t


def mix(c1, c2, t):
    return tuple(lerp(a, b, t) for a, b in zip(c1, c2))


def setc(c, col, a=1.0):
    if len(col) == 4:
        c.set_source_rgba(col[0], col[1], col[2], col[3] * a)
    else:
        c.set_source_rgba(col[0], col[1], col[2], a)


def rrpath(c, x, y, w, h, r):
    r = min(r, w / 2, h / 2)
    c.new_sub_path()
    c.arc(x + w - r, y + r, r, -math.pi / 2, 0)
    c.arc(x + w - r, y + h - r, r, 0, math.pi / 2)
    c.arc(x + r, y + h - r, r, math.pi / 2, math.pi)
    c.arc(x + r, y + r, r, math.pi, 1.5 * math.pi)
    c.close_path()


def rr(c, x, y, w, h, r, fill=None, a=1.0, stroke=None, lw=2, sa=None):
    rrpath(c, x, y, w, h, r)
    if fill is not None:
        setc(c, fill, a)
        if stroke is not None:
            c.fill_preserve()
        else:
            c.fill()
    if stroke is not None:
        setc(c, stroke, a if sa is None else sa)
        c.set_line_width(lw)
        c.stroke()


def circ(c, x, y, r, fill=None, a=1.0, stroke=None, lw=2):
    c.new_sub_path()
    c.arc(x, y, max(r, 0.01), 0, 2 * math.pi)
    if fill is not None:
        setc(c, fill, a)
        if stroke is not None:
            c.fill_preserve()
        else:
            c.fill()
    if stroke is not None:
        setc(c, stroke, a)
        c.set_line_width(lw)
        c.stroke()


def ell(c, x, y, rx, ry, fill, a=1.0):
    c.save()
    c.translate(x, y)
    c.scale(rx, ry)
    c.new_sub_path()
    c.arc(0, 0, 1, 0, 2 * math.pi)
    c.restore()
    setc(c, fill, a)
    c.fill()


def line(c, x1, y1, x2, y2, col=INK, lw=2, a=1.0, dash=None, off=0, cap=cairo.LINE_CAP_ROUND):
    c.save()
    setc(c, col, a)
    c.set_line_width(lw)
    c.set_line_cap(cap)
    if dash:
        c.set_dash(dash, off)
    c.move_to(x1, y1)
    c.line_to(x2, y2)
    c.stroke()
    c.restore()


def poly(c, pts, fill=None, a=1.0, stroke=None, lw=2, close=True):
    c.new_path()
    c.move_to(*pts[0])
    for p in pts[1:]:
        c.line_to(*p)
    if close:
        c.close_path()
    if fill is not None:
        setc(c, fill, a)
        if stroke is not None:
            c.fill_preserve()
        else:
            c.fill()
    if stroke is not None:
        setc(c, stroke, a)
        c.set_line_width(lw)
        c.set_line_join(cairo.LINE_JOIN_ROUND)
        c.stroke()


def text(c, s, x, y, size=24, col=INK, align="c", bold=False, a=1.0, italic=False):
    c.save()
    c.select_font_face(FONT, cairo.FONT_SLANT_ITALIC if italic else cairo.FONT_SLANT_NORMAL,
                       cairo.FONT_WEIGHT_BOLD if bold else cairo.FONT_WEIGHT_NORMAL)
    c.set_font_size(size)
    ext = c.text_extents(s)
    if align == "c":
        px = x - ext.x_advance / 2
    elif align == "r":
        px = x - ext.x_advance
    else:
        px = x
    setc(c, col, a)
    c.move_to(px, y + size * 0.35)
    c.show_text(s)
    c.restore()
    return ext.x_advance


def tw(c, s, size, bold=False):
    c.save()
    c.select_font_face(FONT, cairo.FONT_SLANT_NORMAL,
                       cairo.FONT_WEIGHT_BOLD if bold else cairo.FONT_WEIGHT_NORMAL)
    c.set_font_size(size)
    v = c.text_extents(s).x_advance
    c.restore()
    return v


def ptext(c, lines, x, y, size=24, col=INK, align="c", bold=False, a=1.0, lh=1.3):
    for i, s in enumerate(lines):
        text(c, s, x, y + i * size * lh, size, col, align, bold, a)


def pill(c, x, y, s, col=BLUE, a=1.0, size=20, tcol=WHITE, bold=True, padx=16, h=None):
    w = tw(c, s, size, bold) + padx * 2
    h = h or size * 1.7
    rr(c, x - w / 2, y - h / 2, w, h, h / 2, col, a)
    text(c, s, x, y, size, tcol, "c", bold, a)
    return w


def label(c, x, y, s, col=BLUE, a=1.0, size=20, tx=None, ty=None):
    """Etiqueta identificativa con línea hacia el elemento (x,y)."""
    if a <= 0.01:
        return
    tx = x if tx is None else tx
    ty = y - 70 if ty is None else ty
    line(c, x, y, tx, ty, col, 3, a)
    circ(c, x, y, 5, col, a)
    pill(c, tx, ty, s, col, a, size)


def ring(c, x, y, r, T, col=ORANGE, a=1.0, lw=4):
    if a <= 0.01:
        return
    p = (T * 1.2) % 1.0
    circ(c, x, y, r, None, a, col, lw)
    circ(c, x, y, r + p * 26, None, a * (1 - p) * 0.8, col, 3)


def box_hl(c, x, y, w, h, col=ORANGE, a=1.0, T=0, lw=4, r=14):
    if a <= 0.01:
        return
    pul = 0.6 + 0.4 * math.sin(T * 5)
    rr(c, x - 6, y - 6, w + 12, h + 12, r, None, a, col, lw + pul)


def spotlight(c, x, y, r, a):
    if a <= 0.01:
        return
    c.save()
    c.rectangle(-4000, -4000, 9000, 9000)
    c.new_sub_path()
    c.arc(x, y, r, 0, 2 * math.pi)
    c.set_fill_rule(cairo.FILL_RULE_EVEN_ODD)
    c.set_source_rgba(0.05, 0.08, 0.2, 0.45 * a)
    c.fill()
    c.restore()


def arrow(c, x1, y1, x2, y2, p=1.0, col=INK, lw=4, a=1.0, head=14, dash=None):
    if p <= 0.01:
        return
    xe = lerp(x1, x2, p)
    ye = lerp(y1, y2, p)
    ang = math.atan2(y2 - y1, x2 - x1)
    d = math.hypot(xe - x1, ye - y1)
    bx = xe - math.cos(ang) * head * 0.6 if d > head else xe
    by = ye - math.sin(ang) * head * 0.6 if d > head else ye
    line(c, x1, y1, bx, by, col, lw, a, dash)
    if d > head * 0.8:
        poly(c, [(xe, ye),
                 (xe - head * math.cos(ang - 0.45), ye - head * math.sin(ang - 0.45)),
                 (xe - head * math.cos(ang + 0.45), ye - head * math.sin(ang + 0.45))], col, a)


def flow(c, pts, T, col=BLUE, a=1.0, n=4, speed=0.5, r=6, lw=0, trail=False):
    """Paquetes de datos que recorren una polilínea."""
    if a <= 0.01:
        return
    segs = []
    tot = 0
    for i in range(len(pts) - 1):
        d = math.hypot(pts[i + 1][0] - pts[i][0], pts[i + 1][1] - pts[i][1])
        segs.append(d)
        tot += d
    if tot <= 0:
        return
    for k in range(n):
        u = ((T * speed) + k / n) % 1.0
        dist = u * tot
        for i, d in enumerate(segs):
            if dist <= d:
                f = dist / d if d else 0
                x = lerp(pts[i][0], pts[i + 1][0], f)
                y = lerp(pts[i][1], pts[i + 1][1], f)
                circ(c, x, y, r, col, a)
                circ(c, x, y, r * 1.9, None, a * 0.35, col, 2)
                break
            dist -= d


def waves(c, x, y, T, col=BLUE, rmax=160, a=1.0, n=3, a0=0, a1=2 * math.pi, lw=4, speed=0.45):
    if a <= 0.01:
        return
    for k in range(n):
        u = (T * speed + k / n) % 1.0
        r = 14 + u * rmax
        c.new_path()
        c.arc(x, y, r, a0, a1)
        setc(c, col, a * (1 - u) ** 1.2)
        c.set_line_width(lw)
        c.stroke()


def wifi_icon(c, x, y, s=1.0, level=3, col=BLUE, a=1.0, dim=LGRAY):
    for i in range(3):
        r = (i + 1) * 9 * s
        on = level > i
        c.new_path()
        c.arc(x, y, r, -math.pi * 0.75, -math.pi * 0.25)
        setc(c, col if on else dim, a)
        c.set_line_width(3.2 * s)
        c.set_line_cap(cairo.LINE_CAP_ROUND)
        c.stroke()
    circ(c, x, y - 0.5 * s, 2.6 * s, col if level > 0 else dim, a)


# ---------------------------------------------------------------- dispositivos
def shadow(c, x, y, w, a=0.18):
    ell(c, x, y, w, w * 0.22, (0, 0, 0), a)


def router(c, x, y, s=1.0, a=1.0, T=0, glow=None):
    c.save(); c.translate(x, y); c.scale(s, s)
    shadow(c, 0, 16, 52, 0.18 * a)
    if glow:
        circ(c, 0, -10, 66, glow, 0.18 * a)
    for sx in (-1, 1):
        line(c, sx * 32, -12, sx * 40, -54, (0.35, 0.4, 0.5), 7, a)
        line(c, sx * 32, -12, sx * 40, -54, (0.55, 0.6, 0.7), 3, a)
    rr(c, -50, -14, 100, 30, 10, (0.97, 0.98, 1.0), a, (0.55, 0.6, 0.72), 3)
    rr(c, -50, 4, 100, 12, 6, (0.88, 0.9, 0.96), a)
    for i in range(3):
        on = (int(T * 3 + i) % 3 != 0)
        circ(c, -30 + i * 12, 2, 3.2, GREEN if on else (0.5, 0.6, 0.5), a)
    text(c, "", 0, 0)
    c.restore()


def node(c, x, y, s=1.0, kind="sat", a=1.0, T=0, glow=False):
    col = BLUE if kind == "main" else TEAL
    c.save(); c.translate(x, y); c.scale(s, s)
    shadow(c, 0, 30, 28, 0.18 * a)
    if glow:
        circ(c, 0, 0, 70, col, 0.16 * a)
    rr(c, -22, -34, 44, 64, 20, (0.97, 0.98, 1.0), a, (0.55, 0.6, 0.72), 3)
    ell(c, 0, -14, 13, 4.2, col, a * (0.65 + 0.35 * math.sin(T * 4)))
    rr(c, -16, 12, 32, 6, 3, (0.86, 0.88, 0.94), a)
    c.restore()


def repeater(c, x, y, s=1.0, a=1.0, T=0, ok=True):
    c.save(); c.translate(x, y); c.scale(s, s)
    shadow(c, 0, 32, 28, 0.15 * a)
    line(c, -8, 26, -8, 38, (0.4, 0.4, 0.45), 4, a)
    line(c, 8, 26, 8, 38, (0.4, 0.4, 0.45), 4, a)
    rr(c, -24, -30, 48, 58, 8, (0.98, 0.97, 0.94), a, (0.6, 0.55, 0.5), 3)
    rr(c, -24, 8, 48, 8, 0, ORANGE, a)
    circ(c, 0, -12, 4, GREEN if ok else RED, a * (0.6 + 0.4 * math.sin(T * 5)) if ok else a)
    for sx in (-1, 1):
        line(c, sx * 14, -30, sx * 17, -44, (0.45, 0.45, 0.5), 4, a)
    c.restore()


def plc(c, x, y, s=1.0, a=1.0, T=0, wifi=False, eth=False, col=PURPLE):
    c.save(); c.translate(x, y); c.scale(s, s)
    shadow(c, 0, 32, 26, 0.15 * a)
    line(c, -8, 26, -8, 38, (0.4, 0.4, 0.45), 4, a)
    line(c, 8, 26, 8, 38, (0.4, 0.4, 0.45), 4, a)
    rr(c, -22, -30, 44, 58, 8, (0.96, 0.96, 0.99), a, (0.55, 0.55, 0.72), 3)
    rr(c, -22, 12, 44, 8, 0, col, a)
    circ(c, 0, -12, 3.6, GREEN, a * (0.6 + 0.4 * math.sin(T * 5)))
    if eth:
        rr(c, -9, -2, 18, 10, 2, (0.2, 0.22, 0.3), a)
    if wifi:
        wifi_icon(c, 0, -2, 0.9, 3, col, a)
    c.restore()


def phone(c, x, y, s=1.0, a=1.0, level=3, col=BLUE, bad=False, T=0):
    c.save(); c.translate(x, y); c.scale(s, s)
    rr(c, -15, -27, 30, 54, 6, (0.1, 0.12, 0.18), a)
    rr(c, -12, -22, 24, 42, 3, (0.93, 0.96, 1.0), a)
    if bad:
        wifi_icon(c, 0, -6, 0.9, 0, GRAY, a)
        c.save(); c.translate(0, 8); c.rotate(T * 6)
        c.new_path(); c.arc(0, 0, 5, 0, 4.4); setc(c, ORANGE, a); c.set_line_width(2.2); c.stroke()
        c.restore()
    else:
        wifi_icon(c, 0, -2, 1.0, level, col, a)
    c.restore()


def laptop(c, x, y, s=1.0, a=1.0, level=3):
    c.save(); c.translate(x, y); c.scale(s, s)
    shadow(c, 0, 20, 44, 0.15 * a)
    rr(c, -34, -30, 68, 42, 5, (0.15, 0.17, 0.24), a)
    rr(c, -30, -26, 60, 34, 2, (0.92, 0.95, 1.0), a)
    wifi_icon(c, 0, -8, 1.0, level, BLUE, a)
    poly(c, [(-42, 14), (42, 14), (36, 22), (-36, 22)], (0.7, 0.73, 0.8), a)
    c.restore()


def tv(c, x, y, s=1.0, a=1.0, level=3):
    c.save(); c.translate(x, y); c.scale(s, s)
    rr(c, -44, -30, 88, 54, 4, (0.12, 0.13, 0.18), a)
    rr(c, -40, -26, 80, 46, 2, (0.55, 0.78, 0.98), a)
    poly(c, [(-40, 20), (-10, -6), (10, 8), (24, -2), (40, 14), (40, 20)], (0.3, 0.7, 0.45), a)
    circ(c, 22, -14, 5, YELLOW, a)
    rr(c, -14, 24, 28, 5, 2, (0.3, 0.3, 0.38), a)
    wifi_icon(c, 30, -16, 0.5, level, WHITE, a) if level else None
    c.restore()


def cloud(c, x, y, s=1.0, a=1.0, col=(0.97, 0.98, 1.0), txt="Internet"):
    c.save(); c.translate(x, y); c.scale(s, s)
    parts = ((-34, 6, 26), (0, -8, 34), (34, 6, 26), (-12, 14, 28), (14, 14, 28))
    for dx, dy, r in parts:
        circ(c, dx, dy, r, None, a, (0.55, 0.65, 0.88), 4)
    for dx, dy, r in parts:
        circ(c, dx, dy, r - 1, col, a)
    c.restore()
    if txt:
        text(c, txt, x, y + 4 * s, 16 * s, INK, "c", True, a)


def outlet(c, x, y, a=1.0, s=1.0):
    rr(c, x - 9 * s, y - 9 * s, 18 * s, 18 * s, 4, (0.96, 0.96, 0.9), a, (0.6, 0.6, 0.55), 2)
    circ(c, x - 3 * s, y, 1.6 * s, INK, a)
    circ(c, x + 3 * s, y, 1.6 * s, INK, a)


# -------------------------------------------------------------------- casa
X0, Y0, RW, RH = 330, 120, 300, 220
ROOM_NAMES = ["Dormitorio", "Pasillo", "Baño", "Cocina", "Salón", "Despacho"]
RCENT = [(X0 + RW * (i % 3) + RW / 2, Y0 + RH * (i // 3) + RH / 2) for i in range(6)]
FLOORS = [(0.99, 0.93, 0.85), (0.93, 0.95, 0.99), (0.9, 0.97, 0.97),
          (0.99, 0.96, 0.84), (0.96, 0.93, 0.99), (0.92, 0.97, 0.9)]


def room_rect(i):
    return (X0 + RW * (i % 3), Y0 + RH * (i // 3), RW, RH)


def room_tint(c, i, col, a):
    if a <= 0.01:
        return
    x, y, w, h = room_rect(i)
    c.rectangle(x, y, w, h)
    setc(c, col, a)
    c.fill()


def furniture(c, a=1.0):
    # dormitorio: cama
    x, y = RCENT[0]
    rr(c, x - 100, y - 20, 90, 60, 8, (0.55, 0.62, 0.85), a)
    rr(c, x - 100, y - 20, 22, 60, 8, (0.95, 0.95, 1.0), a)
    rr(c, x - 108, y - 28, 8, 76, 3, (0.5, 0.35, 0.25), a)
    # baño
    x, y = RCENT[2]
    rr(c, x + 20, y - 30, 80, 44, 14, (0.95, 0.98, 1.0), a, (0.6, 0.7, 0.8), 2)
    circ(c, x - 70, y + 40, 16, (0.95, 0.98, 1.0), a, (0.6, 0.7, 0.8), 2)
    # cocina
    x, y = RCENT[3]
    rr(c, x - 120, y + 52, 240, 22, 4, (0.75, 0.6, 0.45), a)
    rr(c, x - 60, y - 12, 120, 40, 6, (0.8, 0.65, 0.5), a)
    circ(c, x - 40, y - 38, 12, (0.85, 0.85, 0.9), a, (0.5, 0.5, 0.6), 2)
    # salón: sofá y mesa
    x, y = RCENT[4]
    rr(c, x - 60, y + 38, 120, 34, 12, (0.62, 0.5, 0.85), a)
    rr(c, x - 60, y + 24, 120, 20, 10, (0.7, 0.6, 0.92), a)
    rr(c, x - 28, y - 4, 56, 22, 6, (0.8, 0.65, 0.5), a)
    # despacho
    x, y = RCENT[5]
    rr(c, x - 90, y - 70, 120, 26, 4, (0.75, 0.6, 0.45), a)
    rr(c, x - 24, y - 40, 28, 28, 8, (0.45, 0.5, 0.7), a)
    # pasillo: alfombra
    x, y = RCENT[1]
    rr(c, x - 100, y + 52, 200, 22, 10, (0.8, 0.85, 0.95), a)


def house(c, a=1.0, thick=(), furn=True, names=True, wallcol=(0.32, 0.36, 0.48)):
    x, y, w, h = X0, Y0, RW * 3, RH * 2
    # suelo
    for i in range(6):
        rx, ry, rw_, rh_ = room_rect(i)
        c.rectangle(rx, ry, rw_, rh_)
        setc(c, FLOORS[i], a)
        c.fill()
    if furn:
        furniture(c, a)
    if names:
        for i in range(6):
            rx, ry, _, _ = room_rect(i)
            text(c, ROOM_NAMES[i].upper(), rx + 14, ry + 16, 13, (0.45, 0.5, 0.62), "l", True, a * 0.9)
    # paredes interiores con puertas
    wc = wallcol
    for vx in (X0 + RW, X0 + 2 * RW):
        for r0 in (Y0, Y0 + RH):
            line(c, vx, r0, vx, r0 + RH / 2 - 28, wc, 7, a, cap=cairo.LINE_CAP_BUTT)
            line(c, vx, r0 + RH / 2 + 28, vx, r0 + RH, wc, 7, a, cap=cairo.LINE_CAP_BUTT)
    ym = Y0 + RH
    for k in range(3):
        xs = X0 + RW * k
        line(c, xs, ym, xs + RW / 2 - 28, ym, wc, 7, a, cap=cairo.LINE_CAP_BUTT)
        line(c, xs + RW / 2 + 28, ym, xs + RW, ym, wc, 7, a, cap=cairo.LINE_CAP_BUTT)
    # paredes gruesas (índice de pared vertical: 0 = entre col0-col1, 1 = col1-col2)
    for t in thick:
        vx = X0 + RW * (t + 1)
        for r0 in (Y0, Y0 + RH):
            line(c, vx, r0, vx, r0 + RH / 2 - 28, (0.55, 0.3, 0.25), 20, a, cap=cairo.LINE_CAP_BUTT)
            line(c, vx, r0 + RH / 2 + 28, vx, r0 + RH, (0.55, 0.3, 0.25), 20, a, cap=cairo.LINE_CAP_BUTT)
            for k in range(8):
                yy = r0 + 10 + k * (RH / 2 - 28) / 8
                line(c, vx - 10, yy, vx + 10, yy, (0.4, 0.2, 0.18), 1, a)
    rr(c, x, y, w, h, 0, None, a, wc, 10)


def pill_text_bar(c, x, y, w, h, frac, col, a=1.0):
    rr(c, x, y, w, h, h / 2, LGRAY, a)
    if frac > 0.02:
        rr(c, x, y, w * frac, h, h / 2, col, a)


# -------------------------------------------------------------- personajes
PROF = dict(skin=(0.96, 0.78, 0.64), hair=(0.55, 0.57, 0.62), style="short", shirt=(0.15, 0.45, 0.55),
            pants=(0.2, 0.22, 0.3), glasses=True, tie=True, beard=False)
LUCIA = dict(skin=(0.94, 0.74, 0.58), hair=(0.2, 0.12, 0.1), style="long", shirt=(1.0, 0.76, 0.2),
             pants=(0.3, 0.38, 0.6), glasses=False)
PABLO = dict(skin=(0.88, 0.66, 0.5), hair=(0.15, 0.1, 0.08), style="cap", shirt=(0.9, 0.3, 0.32),
             pants=(0.25, 0.28, 0.4), glasses=False)
CARMEN = dict(skin=(0.97, 0.8, 0.68), hair=(0.85, 0.85, 0.88), style="bun", shirt=(0.55, 0.4, 0.8),
              pants=(0.3, 0.3, 0.38), glasses=True)


def person(c, x, y, s, spec, T=0.0, mouth=0.0, point=None, hold=None, face="ok", walk=0.0,
           flip=False, a=1.0, wave=False, stick=None):
    """x,y = pies. point=(dx,dy) vector hacia el objetivo (en pantalla, sin flip).
    hold = 'phone' | 'laptop'. stick: longitud de puntero (px) si se señala."""
    c.save()
    c.translate(x, y)
    if flip:
        c.scale(-1, 1)
    c.scale(s, s)
    bob = math.sin(T * 2.2) * 1.2 if not walk else abs(math.sin(walk)) * -4
    skin, hair = spec["skin"], spec["hair"]
    # sombra
    ell(c, 0, 2, 38, 7, (0, 0, 0), 0.16 * a)
    # piernas
    for i, sx in enumerate((-1, 1)):
        sw = math.sin(walk + i * math.pi) * 14 if walk else 0
        line(c, sx * 11 + sw * 0.4, -72 + bob, sx * 11 + sw, -6, spec["pants"], 17, a)
        ell(c, sx * 11 + sw + 4, -3, 14, 6, (0.12, 0.12, 0.16), a)
    c.translate(0, bob)
    # brazo trasero (izquierdo en pantalla)
    lsw = math.sin(walk) * 14 if walk else math.sin(T * 1.7) * 2
    line(c, -29, -142, -34 + lsw * 0.3, -86, spec["shirt"], 14, a)
    circ(c, -34 + lsw * 0.3, -80, 8, skin, a)
    # pelo trasero (larga)
    if spec["style"] == "long":
        rr(c, -36, -224, 72, 92, 26, hair, a)
    # torso
    rr(c, -31, -152, 62, 86, 20, spec["shirt"], a)
    if spec.get("tie"):
        poly(c, [(-8, -152), (8, -152), (0, -138)], (0.95, 0.95, 0.98), a)
        poly(c, [(0, -140), (6, -128), (0, -100), (-6, -128)], ORANGE, a)
        line(c, -31, -148, -31, -70, (0.1, 0.35, 0.45), 3, a)
        line(c, 31, -148, 31, -70, (0.1, 0.35, 0.45), 3, a)
    # cuello y cabeza
    rr(c, -8, -164, 16, 16, 4, mix(skin, (0, 0, 0), 0.1), a)
    circ(c, 0, -190, 36, skin, a)
    # pelo
    st = spec["style"]
    if st == "short":
        c.new_path(); c.arc(0, -194, 37, math.pi * 1.03, math.pi * 1.97)
        c.close_path(); setc(c, hair, a); c.fill()
        circ(c, -34, -188, 7, hair, a); circ(c, 34, -188, 7, hair, a)
    elif st == "long":
        c.new_path(); c.arc(0, -194, 38, math.pi * 0.98, math.pi * 2.02)
        c.close_path(); setc(c, hair, a); c.fill()
        ell(c, 0, -216, 30, 12, hair, a)
    elif st == "cap":
        c.new_path(); c.arc(0, -196, 38, math.pi, 2 * math.pi)
        c.close_path(); setc(c, (0.2, 0.45, 0.9), a); c.fill()
        rr(c, 6, -204, 46, 10, 5, (0.15, 0.35, 0.75), a)
    elif st == "bun":
        c.new_path(); c.arc(0, -194, 37, math.pi * 1.0, math.pi * 2.0)
        c.close_path(); setc(c, hair, a); c.fill()
        circ(c, 0, -232, 14, hair, a)
    # ojos / cejas
    blink = (int(T * 10) % 47 == 0)
    ex = 13
    for sx in (-1, 1):
        if blink:
            line(c, sx * ex - 5, -192, sx * ex + 5, -192, INK, 2.5, a)
        else:
            circ(c, sx * ex + 2, -192, 4.2, INK, a)
            circ(c, sx * ex + 3.4, -193.4, 1.4, WHITE, a)
        by = -204
        if face == "sad":
            line(c, sx * ex - 6, by + (3 if sx < 0 else -1), sx * ex + 6, by + (-1 if sx < 0 else 3), INK, 2.4, a)
        elif face == "think":
            line(c, sx * ex - 6, by + (0 if sx < 0 else -3), sx * ex + 6, by + (0 if sx < 0 else -3), INK, 2.4, a)
        else:
            line(c, sx * ex - 6, by, sx * ex + 6, by - 1, INK, 2.2, a)
    if spec.get("glasses"):
        for sx in (-1, 1):
            circ(c, sx * ex + 2, -192, 11, None, a, (0.2, 0.2, 0.28), 2.4)
        line(c, -2, -192, 4, -192, (0.2, 0.2, 0.28), 2.4, a)
    # mejillas
    circ(c, -22, -180, 5, (1, 0.55, 0.55), 0.35 * a)
    circ(c, 24, -180, 5, (1, 0.55, 0.55), 0.35 * a)
    # boca
    my = -170
    if face == "sad":
        c.new_path(); c.arc(4, my + 8, 8, math.pi * 1.15, math.pi * 1.85); setc(c, INK, a); c.set_line_width(2.6); c.stroke()
    elif mouth > 0.06:
        ell(c, 4, my, 8 + 2 * mouth, 2 + 8 * mouth, (0.35, 0.1, 0.12), a)
        if mouth > 0.4:
            ell(c, 4, my + 3 + 2 * mouth, 5, 2.2 * mouth, (0.95, 0.5, 0.5), a)
    elif face == "happy":
        c.new_path(); c.arc(4, my - 3, 10, math.pi * 0.15, math.pi * 0.85); setc(c, INK, a); c.set_line_width(2.8); c.stroke()
    else:
        c.new_path(); c.arc(4, my - 5, 8, math.pi * 0.2, math.pi * 0.8); setc(c, INK, a); c.set_line_width(2.4); c.stroke()
    # brazo delantero (derecho en pantalla)
    sh = (28, -142)
    if point is not None:
        d = math.hypot(*point) or 1
        ang = math.atan2(point[1], point[0])
        L = 66
        hx, hy = sh[0] + math.cos(ang) * L, sh[1] + math.sin(ang) * L
        line(c, sh[0], sh[1], hx, hy, spec["shirt"], 14, a)
        circ(c, hx, hy, 8, skin, a)
        if stick:
            ex2, ey2 = hx + math.cos(ang) * stick, hy + math.sin(ang) * stick
            line(c, hx - math.cos(ang) * 14, hy - math.sin(ang) * 14, ex2, ey2, (0.55, 0.4, 0.25), 4, a)
            circ(c, ex2, ey2, 4.5, RED, a)
    elif hold == "phone":
        line(c, sh[0], sh[1], 44, -112, spec["shirt"], 14, a)
        circ(c, 46, -112, 8, skin, a)
        rr(c, 40, -150, 24, 40, 5, (0.1, 0.12, 0.18), a)
        rr(c, 43, -146, 18, 31, 2, (0.9, 0.95, 1.0), a)
    elif hold == "laptop":
        line(c, sh[0], sh[1], 40, -104, spec["shirt"], 14, a)
        circ(c, 46, -102, 8, skin, a)
    elif wave:
        w = math.sin(T * 9) * 0.35
        hx, hy = sh[0] + 22 + math.sin(w) * 8, sh[1] - 56
        line(c, sh[0], sh[1], hx, hy, spec["shirt"], 14, a)
        circ(c, hx, hy, 8, skin, a)
    else:
        rsw = -math.sin(walk) * 14 if walk else math.sin(T * 1.9 + 1) * 2 + mouth * 6
        line(c, sh[0], sh[1], 34 + rsw * 0.3, -88 - mouth * 6, spec["shirt"], 14, a)
        circ(c, 34 + rsw * 0.3, -82 - mouth * 6, 8, skin, a)
    c.restore()


# ----------------------------------------------------------------- fondos
def bg_plain(c, T=0, floor=True, col1=(0.93, 0.96, 1.0), col2=(0.84, 0.9, 0.99)):
    g = cairo.LinearGradient(0, 0, 0, H)
    g.add_color_stop_rgb(0, *col1)
    g.add_color_stop_rgb(1, *col2)
    c.rectangle(-200, -200, W + 400, H + 400)
    c.set_source(g)
    c.fill()
    for i in range(0, W + 60, 40):
        for j in range(0, H + 60, 40):
            circ(c, i + (T * 4) % 40, j, 1.4, (0.55, 0.65, 0.85), 0.35)
    if floor:
        c.rectangle(-200, 618, W + 400, 300)
        setc(c, (0.78, 0.84, 0.94))
        c.fill()


def bg_class(c, T=0):
    c.rectangle(-300, -300, W + 600, H + 600)
    setc(c, (0.96, 0.93, 0.86)); c.fill()
    c.rectangle(-300, 560, W + 600, 400)
    setc(c, (0.72, 0.62, 0.5)); c.fill()
    for i in range(-300, W + 300, 90):
        line(c, i, 560, i - 60, 720, (0.65, 0.55, 0.44), 2, 0.7)
    # ventana
    rr(c, 40, 80, 190, 250, 6, (0.72, 0.88, 1.0), 1, (0.85, 0.85, 0.9), 8)
    line(c, 135, 80, 135, 330, (0.85, 0.85, 0.9), 6)
    line(c, 40, 205, 230, 205, (0.85, 0.85, 0.9), 6)
    circ(c, 80, 130, 14, (1, 0.9, 0.5), 0.9)
    # pizarra
    rr(c, 300, 44, 940, 480, 14, (0.28, 0.3, 0.36), 1)
    rr(c, 316, 60, 908, 448, 8, (0.97, 0.98, 0.99), 1)
    rr(c, 300, 512, 940, 14, 4, (0.45, 0.45, 0.5), 1)
    # estantería
    rr(c, 1130, 540, 90, 20, 2, (0.5, 0.36, 0.25), 0)  # (oculta)
    # reloj
    circ(c, 1262, 300, 0, WHITE, 0)


def bg_dark(c, T=0):
    g = cairo.LinearGradient(0, 0, W, H)
    g.add_color_stop_rgb(0, 0.09, 0.14, 0.32)
    g.add_color_stop_rgb(1, 0.14, 0.3, 0.55)
    c.rectangle(-200, -200, W + 400, H + 400)
    c.set_source(g)
    c.fill()
    for k in range(26):
        x = (k * 97 + T * 8 * (1 + k % 3)) % (W + 100) - 50
        y = (k * 61) % 700
        circ(c, x, y, 2 + k % 3, (0.6, 0.8, 1), 0.25)
    # malla decorativa
    pts = [((k * 137) % 1300, (k * 89) % 640) for k in range(14)]
    for i, p in enumerate(pts):
        for q in pts[i + 1:]:
            d = math.hypot(p[0] - q[0], p[1] - q[1])
            if d < 260:
                line(c, p[0], p[1], q[0], q[1], (0.5, 0.75, 1.0), 1.2, 0.18)
        circ(c, p[0], p[1], 4, (0.6, 0.85, 1.0), 0.3)


# ----------------------------------------------------------------- iso 3D
def iso(x, y, z, ox=760, oy=430, k=1.0):
    """Proyección isométrica: x,y en el plano del suelo, z altura."""
    return (ox + (x - y) * 0.866 * k, oy + (x + y) * 0.5 * k - z * k)


def iso_box(c, x, y, z, dx, dy, dz, top, left=None, right=None, a=1.0, ox=760, oy=430, k=1.0, stroke=None):
    left = left or mix(top, (0, 0, 0), 0.18)
    right = right or mix(top, (0, 0, 0), 0.32)
    p = lambda X, Y, Z: iso(X, Y, Z, ox, oy, k)
    poly(c, [p(x, y, z + dz), p(x + dx, y, z + dz), p(x + dx, y + dy, z + dz), p(x, y + dy, z + dz)], top, a, stroke, 1.5)
    poly(c, [p(x, y + dy, z + dz), p(x + dx, y + dy, z + dz), p(x + dx, y + dy, z), p(x, y + dy, z)], left, a, stroke, 1.5)
    poly(c, [p(x + dx, y, z + dz), p(x + dx, y + dy, z + dz), p(x + dx, y + dy, z), p(x + dx, y, z)], right, a, stroke, 1.5)


class Cam:
    def __init__(self, cx=760, cy=340, z=1.0):
        self.cx, self.cy, self.z = cx, cy, z

    def apply(self, c):
        c.translate(760, 340)
        c.scale(self.z, self.z)
        c.translate(-self.cx, -self.cy)

    def w2s(self, x, y):
        return ((x - self.cx) * self.z + 760, (y - self.cy) * self.z + 340)
