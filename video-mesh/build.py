# -*- coding: utf-8 -*-
import sys, os, time, subprocess
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from multiprocessing import Pool
import engine, content

OUT = os.path.join(engine.HERE, "Redes_Mesh_Repetidores_PLC_clase.mp4")


def main(only=None):
    os.makedirs(engine.BUILD, exist_ok=True)
    t0 = time.time()
    scenes = [engine.Scene(d).build() for d in content.SCENES]
    total = sum(s.dur for s in scenes)
    print(f"voz lista: {len(scenes)} escenas, {total/60:.1f} min ({time.time()-t0:.0f}s)", flush=True)
    engine.build_audio(scenes, os.path.join(engine.BUILD, "audio.wav"))
    engine.srt(scenes, os.path.join(engine.HERE, "subtitulos_es.srt"))
    engine.srt(scenes, os.path.join(engine.HERE, "subtitulos_es.vtt"), vtt=True)
    print("audio y subtítulos listos", flush=True)
    jobs = [(i, os.path.join(engine.BUILD, f"scene_{i:02d}.mp4")) for i in range(len(scenes))]
    order = sorted(jobs, key=lambda j: -scenes[j[0]].nframes)
    done = 0
    with Pool(4) as p:
        for idx, path in p.imap_unordered(engine.render_scene, order):
            done += 1
            print(f"[{done}/{len(jobs)}] {content.SCENES[idx]['id']} ({time.time()-t0:.0f}s)", flush=True)
    lst = os.path.join(engine.BUILD, "list.txt")
    open(lst, "w").write("".join(f"file '{p}'\n" for _, p in jobs))
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-f", "concat", "-safe", "0", "-i", lst,
                    "-i", os.path.join(engine.BUILD, "audio.wav"), "-map", "0:v", "-map", "1:a",
                    "-c:v", "copy", "-c:a", "aac", "-b:a", "192k", "-shortest", "-movflags", "+faststart", OUT], check=True)
    print("LISTO", OUT, f"{(time.time()-t0)/60:.1f} min", flush=True)


if __name__ == "__main__":
    main()
