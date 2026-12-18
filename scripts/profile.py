"""Estimate a local rule profile from user-supplied Standard PCB sources."""
from collections import Counter
import json,sys,subprocess
from pathlib import Path
import re

root = Path(__file__).resolve().parents[1]
if len(sys.argv)<2:
    raise SystemExit("python scripts/profile.py PCB1.json [PCB2.json ...]")
widths = Counter()
drills = Counter()
layers = [0.,0.]
for file in sys.argv[1:]:
    stats = json.loads(subprocess.check_output([root/("target/release/pcb-ai.exe" if sys.platform=="win32" else "target/release/pcb-ai"),"inspect",file]))
    widths.update(stats["track_width_mm"])
    drills.update(round(v,3) for v in stats["via_drills_mm"])
    for i,v in enumerate(stats["layer_length_mm"]):
        layers[i] += v
if not widths:
    raise SystemExit("No copper traces")
common = sorted(float(w) for w,_ in widths.most_common(2))
print(json.dumps(dict(width_mm=widths,via_drill_mm=drills,layer_mm=layers),indent=2))
rules = (root/"rules.toml").read_text("utf-8")
for key, value in (("signal",common[0]),("power",common[-1])):
    rules = re.sub("^"+key+r" = .*$", f"{key} = {value}",rules,flags=re.M)
path = root/"output/profile.toml"
path.parent.mkdir(exist_ok=True)
with path.open("x",encoding="utf-8") as f:
    f.write("# Tahmin, kullanım öncesi net sınıflarını kontrol edin\n"+rules)
print(path)

