from pathlib import Path
import json,subprocess,tempfile,xml.etree.ElementTree as ET
from collections import Counter
dir=Path(Path("latest.txt").read_text("utf8").strip())
def read(name):
 return json.loads((dir/(name+'.json')).read_text("utf8"))
spec=read("netlist")
pcb,sch=[read(name)["shape"] for name in ["pcb","schematic"]]
pinnets={p:n['name'] for n in spec['nets'] for p in n['pins']}
refs=[c['ref'] for c in spec['components']]
assert len(set(refs))==len(refs)==26
def libs(shapes):
 return [s.split('#@$') for s in shapes if s.startswith('LIB~')]
pins={}
for ref,lib in zip(refs,libs(pcb),strict=True):
 assert [x.split('~')[10] for x in lib if x.startswith('TEXT~P~')]==[ref]
 for x in lib:
  if x.startswith('PAD~'):
   a=x.split('~')
   assert ref+'.'+a[8] not in pins
   pins[ref+'.'+a[8]]=a[7]
assert len(pins)==89
assert {k:v for k,v in pins.items() if v}==pinnets
assert all(k.startswith("U1.") for k,v in pins.items() if not v)
labels={(a[1],a[2]):a[5] for a in (s.split('~') for s in sch) if a[0]=='N'}
wires={}
for s in sch:
 if s.startswith('W~'):
  a,b,c,d=s.split('~')[1].split()
  wires[(a,b)]=labels[c,d]
assert len(wires)==len(pinnets)==len(labels)
schematic={}
for ref,lib,foot in zip(refs,libs(sch),libs(pcb),strict=True):
 assert lib[0].split('~')[6]==foot[0].split('~')[6]
 assert [x.split('~')[12] for x in lib if x.startswith('T~P~')]==[ref]
 for x in lib:
  if x.startswith('P~'):
   a=x.split('~')
   schematic[ref+'.'+a[3]]=wires.get((a[4],a[5]),'')
assert schematic==pins
for f in dir.glob('*.svg'):
 ET.parse(f)
assert not read('drc-report')['engine_errors']
with tempfile.TemporaryDirectory() as t:
 for doc in ['pcb.json','schematic.json']:
  out=Path(t)/doc
  subprocess.run(['target/release/pcb-ai.exe','roundtrip',dir/doc,out],check=True)
  assert (dir/doc).read_bytes()==out.read_bytes()
print('PASS',len(schematic),'pads',len(pinnets),'wired',len(set(pinnets.values())),'nets')

