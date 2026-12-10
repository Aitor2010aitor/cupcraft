import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
os.environ.setdefault("VSCALE", "1.0")
import engine, content
idx = [s["id"] for s in content.SCENES].index(sys.argv[1])
outs = []
for T in sys.argv[2:]:
    p = f"{engine.SCR}/still_{sys.argv[1]}_{T}.png"
    sc = engine.still(idx, float(T), p)
    outs.append(p)
print(round(sc.dur, 1), "s", [round(x, 1) for x in sc.cues])
print("\n".join(outs))
