import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
os.environ["VSCALE"] = "0.5"
import engine, content, cairo
from PIL import Image
ids = sys.argv[1:] or [s["id"] for s in content.SCENES]
tot = 0
for sid in ids:
    idx = [s["id"] for s in content.SCENES].index(sid)
    sc = engine.Scene(content.SCENES[idx]).build()
    tot += sc.dur
    print(sid, round(sc.dur, 1), "cues", [round(x) for x in sc.cues])
    # 6 fotogramas repartidos en los cues
    pts = [sc.cues[min(i, len(sc.cues) - 1)] + 3.0 for i in range(len(sc.cues))]
    pts = [min(p, sc.dur - 0.5) for p in pts][:6]
    imgs = []
    for k, T in enumerate(pts):
        p = f"{engine.SCR}/c_{sid}_{k}.png"
        engine.still(idx, T, p)
        imgs.append(Image.open(p))
    w, h = imgs[0].size
    sheet = Image.new("RGB", (w * 3, h * ((len(imgs) + 2) // 3)), "white")
    for k, im in enumerate(imgs):
        sheet.paste(im, ((k % 3) * w, (k // 3) * h))
    sheet.save(f"{engine.SCR}/sheet_{sid}.png")
print("TOTAL", round(tot / 60, 1), "min")
