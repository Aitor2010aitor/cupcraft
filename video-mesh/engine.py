# -*- coding: utf-8 -*-
import os, re, math, wave, hashlib, subprocess, sys, json
import numpy as np
import cairo
from lib import *

HERE = os.path.dirname(os.path.abspath(__file__))
BUILD = os.path.join(HERE, "build")
SCR = "/tmp/claude-0/s/252610522119/scratchpad"
VOICE = SCR + "/voice/es_ES-davefx-medium.onnx"
FPS = 24
SCALE = float(os.environ.get("VSCALE", "1.5"))   # 1.5 -> 1920x1080
LENGTH_SCALE = 1.12
LEAD, TAIL, GAP = 0.8, 1.0, 0.55

PRON = [  # (regex, pronunciación TTS) — el subtítulo conserva el texto original
    (r"\bMesh\b|\bmesh\b", "mes"), (r"\bWiFi\b|\bWi-Fi\b|\bwifi\b", "guifi"), (r"\bSSID\b", "ese ese i de"),
    (r"\bPLC\b", "pe ele ce"), (r"\bEthernet\b|\bethernet\b", "etérnet"), (r"\bróuter\b|\bRouter\b|\brouter\b", "rúter"),
    (r"\bRouters\b|\brouters\b", "rúters"), (r"\bXataka\b", "Xatáka"), (r"\bInternet\b", "Internet"),
    (r"\bBasics\b", "Básics"), (r"\bGHz\b", "gigahercios"), (r"\bUSB\b", "u ese be"),
]


def tts_text(s):
    for a, b in PRON:
        s = re.sub(a, b, s)
    return s


# ------------------------------------------------------------------ audio
def _read_wav(p):
    w = wave.open(p)
    n = w.getnframes()
    x = np.frombuffer(w.readframes(n), dtype=np.int16).astype(np.float32) / 32768
    return x, w.getframerate()


_voice = None


def synth(text, cache=True):
    global _voice
    key = hashlib.md5((os.path.basename(VOICE) + str(LENGTH_SCALE) + tts_text(text)).encode()).hexdigest()[:16]
    p = os.path.join(BUILD, "tts", key + ".wav")
    if os.path.exists(p):
        return p
    os.makedirs(os.path.dirname(p), exist_ok=True)
    if _voice is None:
        import warnings; warnings.filterwarnings("ignore")
        from piper import PiperVoice
        _voice = PiperVoice.load(VOICE)
    from piper import SynthesisConfig
    w = wave.open(p, "wb")
    _voice.synthesize_wav(tts_text(text), w, syn_config=SynthesisConfig(length_scale=LENGTH_SCALE, noise_scale=0.55, noise_w_scale=0.6))
    w.close()
    return p


def trim_bounds(x, sr):
    """Inicio/fin del habla (s) para sincronizar subtítulos."""
    thr = max(0.012, np.abs(x).max() * 0.04)
    idx = np.where(np.abs(x) > thr)[0]
    if len(idx) == 0:
        return 0, len(x) / sr
    return max(0, idx[0] / sr - 0.03), min(len(x) / sr, idx[-1] / sr + 0.05)


class Scene:
    def __init__(self, d):
        self.d = d
        self.id = d["id"]
        self.segs = [(s if isinstance(s, tuple) else (s, GAP)) for s in d["segs"]]
        self.lead = d.get("lead", LEAD)
        self.tail = d.get("tail", TAIL)

    def build(self):
        self.cues, self.wavs, self.speech = [], [], []
        t = self.lead
        for text, gap in self.segs:
            p = synth(text)
            x, sr = _read_wav(p)
            dur = len(x) / sr
            a, b = trim_bounds(x, sr)
            self.cues.append(t)
            self.wavs.append((t, x, sr))
            self.speech.append((t + a, t + b, text))
            t += dur + gap
        total = t + self.tail
        self.nframes = int(math.ceil(total * FPS))
        self.dur = self.nframes / FPS
        # envolvente para el movimiento de la boca
        sr = 22050
        buf = np.zeros(int(self.dur * sr) + sr, dtype=np.float32)
        for t0, x, s in self.wavs:
            i = int(t0 * sr)
            buf[i:i + len(x)] += x
        self.voice = buf[:int(self.dur * sr)]
        hop = sr // FPS
        env = np.array([np.sqrt(np.mean(self.voice[i * hop:(i + 1) * hop] ** 2) + 1e-9) for i in range(self.nframes)])
        env = env / (np.percentile(env, 95) + 1e-6)
        env = np.clip(env, 0, 1.2)
        sm_ = np.convolve(env, [0.25, 0.5, 0.25], mode="same")
        self.env = np.clip(sm_ * 1.1, 0, 1)
        self.subs = self._chunks()
        return self

    def _chunks(self, maxc=74):
        out = []
        for t0, t1, text in self.speech:
            parts = re.split(r"(?<=[\.\?\!:;])\s+", text)
            chunks = []
            for p in parts:
                words = p.split()
                cur = ""
                for w in words:
                    if len(cur) + len(w) + 1 > maxc and cur:
                        chunks.append(cur); cur = w
                    else:
                        cur = (cur + " " + w).strip()
                if cur:
                    chunks.append(cur)
            tot = sum(len(ch) + 4 for ch in chunks) or 1
            t = t0
            for ch in chunks:
                d = (t1 - t0) * (len(ch) + 4) / tot
                out.append((t, t + d, ch))
                t += d
        return out


# ------------------------------------------------------------------ cámara / puntero
def keyed(T, cues, keys, default, dur=1.1):
    """Interpolación suavizada entre claves ancladas a las marcas (cue) de la narración."""
    cur = default
    for key in keys:
        cue, off, val = key[0], key[1], key[2:]
        t0 = cues[cue] + off if isinstance(cue, int) else cue
        if T < t0:
            break
        k = sm((T - t0) / dur)
        cur = tuple(lerp(a, b, k) for a, b in zip(cur, val))
        # al terminar la transición el valor queda fijo en val
        if k >= 1:
            cur = tuple(val)
    return cur


def keyed_cam(T, cues, keys, default=(760, 340, 1.0), dur=1.2):
    prev = default
    cur = default
    for key in keys:
        cue, off, val = key[0], key[1], key[2:]
        t0 = cues[cue] + off
        if T < t0:
            break
        k = sm((T - t0) / dur)
        cur = tuple(lerp(a, b, k) for a, b in zip(prev, val))
        if k >= 1:
            prev = tuple(val)
            cur = prev
        else:
            break
    return cur


def keyed_pt(T, cues, keys, dur=0.7):
    """keys: (cue, off, x, y) o (cue, off, None). Devuelve (x, y, fuerza)."""
    pos, p = (760.0, 340.0), 0.0
    prev = (760.0, 340.0, 0.0)
    cur = prev
    for key in keys:
        cue, off, tgt = key[0], key[1], key[2:]
        t0 = cues[cue] + off
        if T < t0:
            break
        goal = (760.0, 340.0, 0.0) if tgt[0] is None else (float(tgt[0]), float(tgt[1]), 1.0)
        if tgt[0] is None:
            goal = (prev[0], prev[1], 0.0)
        k = sm((T - t0) / dur)
        cur = tuple(lerp(a, b, k) for a, b in zip(prev, goal))
        if k >= 1:
            prev = goal
            cur = goal
        else:
            break
    return cur


class Q:
    """Contexto de dibujo que ve cada escena."""
    def __init__(self, sc, T, f):
        self.sc, self.T, self.f = sc, T, f
        self.cues = sc.cues
        self.dur = sc.dur

    def ap(self, i, d=0.8, off=0.0):
        return ap(self.T, self.cues[i] + off, d)

    def at(self, i, off=0.0):
        return self.T - self.cues[i] - off

    def has(self, i, off=0.0):
        return self.T >= self.cues[i] + off

    def mouth(self):
        return float(self.sc.env[min(self.f, self.sc.nframes - 1)])


def render_frame(sc, f, ctx, prof_spec):
    T = f / FPS
    d = sc.d
    q = Q(sc, T, f)
    c = ctx
    c.save()
    c.scale(SCALE, SCALE)
    bg = d.get("bg", "plain")
    if bg == "class":
        bg_class(c, T)
    elif bg == "dark":
        bg_dark(c, T)
    elif bg == "none":
        pass
    else:
        bg_plain(c, T, floor=d.get("floor", True))
    cam = Cam(*keyed_cam(T, sc.cues, d.get("cam", []), (760, 340, 1.0)))
    c.save()
    cam.apply(c)
    d["draw"](c, q)
    c.restore()
    # --- HUD ---
    if d.get("chip"):
        txt = d["chip"]
        w = tw(c, txt, 17, True) + 30
        rr(c, 22, 18, w, 34, 17, INK, 0.85)
        text(c, txt, 22 + w / 2, 35, 17, WHITE, "c", True)
    if d.get("hud"):
        d["hud"](c, q)
    # profesor
    if not d.get("noprof"):
        px, py, ps = d.get("prof", (150, 622, 1.3))
        mouth = q.mouth() if any(a <= T <= b for a, b, _ in sc.speech) else 0
        mx, my, pstr = keyed_pt(T, sc.cues, d.get("point", []))
        if pstr > 0.02:
            shx, shy = px + 28 * ps, py - 142 * ps
            tx, ty = cam.w2s(mx, my) if not d.get("point_screen") else (mx, my)
            rest = 1.25
            ang = math.atan2(ty - shy, tx - shx)
            ang = max(-1.0, min(1.1, ang))
            a_ = lerp(rest, ang, pstr)
            L = 66 * ps
            hx, hy = shx + math.cos(a_) * L, shy + math.sin(a_) * L
            dist = math.hypot(tx - hx, ty - hy)
            stick = max(0, (dist - 44) / ps) * pstr
            stick = min(stick, 900 / ps)
            person(c, px, py, ps, prof_spec, T, mouth, point=(math.cos(a_), math.sin(a_)), face="ok", stick=stick, hold=None)
            # anillo en el objetivo
            if pstr > 0.5:
                sx = hx + math.cos(a_) * (stick * ps)
                sy = hy + math.sin(a_) * (stick * ps)
        else:
            person(c, px, py, ps, prof_spec, T, mouth, face="ok", wave=d.get("wave") and T < sc.cues[0] + 1.6)
    # subtítulos
    for t0, t1, s in sc.subs:
        if t0 - 0.05 <= T <= t1 + 0.35:
            lines = wrap2(c, s, 1040, 27)
            h = 16 + 34 * len(lines)
            wmax = max(tw(c, l, 27, False) for l in lines) + 44
            yb = 700 - h
            rr(c, 640 - wmax / 2, yb, wmax, h - 2, 14, (0.05, 0.07, 0.14), 0.78)
            for i, l in enumerate(lines):
                text(c, l, 640, yb + 8 + 17 + i * 34, 27, WHITE, "c", False)
            break
    # fundido de entrada/salida
    fi = d.get("fade_in", 0.45)
    fo = d.get("fade_out", 0.45)
    a_ = 0.0
    if T < fi:
        a_ = 1 - sm(T / fi)
    if T > sc.dur - fo:
        a_ = max(a_, sm((T - (sc.dur - fo)) / fo))
    if a_ > 0.003:
        c.rectangle(0, 0, W, H)
        c.set_source_rgba(0.97, 0.98, 1.0, a_)
        c.fill()
    c.restore()


def wrap2(c, s, maxw, size):
    words = s.split()
    lines, cur = [], ""
    for w in words:
        t = (cur + " " + w).strip()
        if tw(c, t, size) > maxw and cur:
            lines.append(cur); cur = w
        else:
            cur = t
    if cur:
        lines.append(cur)
    return lines


def render_scene(args):
    idx, outpath = args
    import content
    sc = Scene(content.SCENES[idx]).build()
    if os.path.exists(outpath):
        return idx, outpath
    wpx, hpx = int(W * SCALE), int(H * SCALE)
    surf = cairo.ImageSurface(cairo.FORMAT_ARGB32, wpx, hpx)
    ctx = cairo.Context(surf)
    ctx.set_antialias(cairo.ANTIALIAS_BEST)
    tmp = outpath + ".part.mp4"
    ff = subprocess.Popen(
        ["ffmpeg", "-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "bgra", "-s", f"{wpx}x{hpx}",
         "-r", str(FPS), "-i", "-", "-c:v", "libx264", "-preset", "fast", "-crf", "18", "-pix_fmt", "yuv420p",
         "-movflags", "+faststart", "-f", "mp4", tmp], stdin=subprocess.PIPE)
    for f in range(sc.nframes):
        ctx.save(); ctx.set_operator(cairo.OPERATOR_CLEAR); ctx.paint(); ctx.restore()
        render_frame(sc, f, ctx, content.PROF_SPEC)
        surf.flush()
        ff.stdin.write(bytes(surf.get_data()))
    ff.stdin.close()
    ff.wait()
    os.rename(tmp, outpath)
    return idx, outpath


def still(idx, T, path):
    import content
    sc = Scene(content.SCENES[idx]).build()
    wpx, hpx = int(W * SCALE), int(H * SCALE)
    surf = cairo.ImageSurface(cairo.FORMAT_ARGB32, wpx, hpx)
    ctx = cairo.Context(surf)
    f = min(int(T * FPS), sc.nframes - 1)
    render_frame(sc, f, ctx, content.PROF_SPEC)
    surf.write_to_png(path)
    return sc


# ------------------------------------------------------------------ música
def make_music(total, sr=44100, seed=7):
    rng = np.random.RandomState(seed)
    n = int(total * sr)
    t = np.arange(n) / sr
    chords = [[48, 55, 59, 64], [45, 52, 60, 64], [41, 48, 57, 64], [43, 50, 59, 62]]  # Cmaj7, Am7, Fmaj7, G6
    seg = 8.0
    out = np.zeros(n, dtype=np.float32)
    f = lambda m: 440.0 * 2 ** ((m - 69) / 12)
    nseg = int(total / seg) + 2
    for k in range(nseg):
        ch = chords[k % 4]
        t0 = k * seg
        i0 = int(t0 * sr)
        i1 = min(n, int((t0 + seg + 2.5) * sr))
        if i0 >= n:
            break
        tt = t[i0:i1] - t0
        env = np.minimum(1, tt / 2.5) * np.minimum(1, np.maximum(0, (seg + 2.5 - tt)) / 2.5)
        sig = np.zeros(i1 - i0)
        for m in ch:
            fr = f(m)
            for dt in (-0.8, 0.8):
                sig += np.sin(2 * np.pi * (fr + dt * 0.3) * tt) * 0.5
            sig += np.sin(2 * np.pi * fr * 2 * tt) * 0.12
        out[i0:i1] += (sig * env * 0.05).astype(np.float32)
    # campanitas pentatónicas
    pent = [72, 74, 76, 79, 81, 84, 79, 76]
    tt = 2.0
    step = 0
    while tt < total - 3:
        m = pent[int(rng.randint(0, len(pent)))]
        dur = 3.0
        i0 = int(tt * sr); i1 = min(n, i0 + int(dur * sr))
        x = np.arange(i1 - i0) / sr
        env = np.exp(-x * 1.7) * np.minimum(1, x / 0.01)
        s = (np.sin(2 * np.pi * f(m) * x) + 0.25 * np.sin(2 * np.pi * f(m) * 2.01 * x)) * env * 0.035
        out[i0:i1] += s.astype(np.float32)
        tt += float(rng.choice([2.4, 3.2, 4.0, 4.8]))
    # eco
    d1 = int(0.43 * sr)
    d2 = int(0.71 * sr)
    out2 = out.copy()
    out2[d1:] += out[:-d1] * 0.35
    out2[d2:] += out[:-d2] * 0.25
    return out2


def build_audio(scenes, outwav):
    sr = 22050
    voice = np.concatenate([s.voice for s in scenes]).astype(np.float32)
    total = len(voice) / sr
    tmp = os.path.join(BUILD, "voice22.wav")
    _write(tmp, voice, sr)
    v44 = os.path.join(BUILD, "voice44.wav")
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", tmp, "-ar", "44100", v44], check=True)
    v, _ = _read_wav(v44)
    pk = np.percentile(np.abs(v), 99.8) + 1e-6
    v = v / pk * 0.82
    m = make_music(total + 1)
    n = min(len(v), len(m))
    v, m = v[:n], m[:n]
    # ducking: envolvente suavizada de la voz
    win = 2205
    ev = np.sqrt(np.convolve(v ** 2, np.ones(win) / win, mode="same"))
    ev = np.convolve(ev, np.ones(22050) / 22050, mode="same")
    duck = 1.0 - 0.55 * np.clip(ev / 0.08, 0, 1)
    fade = np.minimum(1, np.arange(n) / (3 * 44100)) * np.minimum(1, (n - np.arange(n)) / (4 * 44100))
    mix_ = v + m * 1.0 * duck * fade
    mix_ = np.tanh(mix_ * 1.1) * 0.92
    _write(outwav, mix_.astype(np.float32), 44100)
    return total


def _write(p, x, sr):
    w = wave.open(p, "wb")
    w.setnchannels(1); w.setsampwidth(2); w.setframerate(sr)
    w.writeframes((np.clip(x, -1, 1) * 32767).astype(np.int16).tobytes())
    w.close()


def srt(scenes, path, vtt=False):
    def fmt(t):
        h = int(t // 3600); m = int(t % 3600 // 60); s = t % 60
        return f"{h:02d}:{m:02d}:{s:06.3f}".replace(".", "." if vtt else ",")
    lines = ["WEBVTT", ""] if vtt else []
    base, n = 0.0, 1
    for sc in scenes:
        for t0, t1, s in sc.subs:
            if not vtt:
                lines.append(str(n))
            lines.append(f"{fmt(base + t0)} --> {fmt(base + t1)}")
            lines.append(s)
            lines.append("")
            n += 1
        base += sc.dur
    open(path, "w", encoding="utf8").write("\n".join(lines))
