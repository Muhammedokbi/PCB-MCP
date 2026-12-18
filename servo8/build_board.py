"""Black-box stdio test, Python 3.11+, no additional dependencies."""
from pathlib import Path
import json
import subprocess
import tempfile
import sys
import xml.etree.ElementTree as ET

root = Path(__file__).resolve().parent
exe = root / "target/release/pcb-mcp"
if sys.platform == "win32":
    exe = exe.with_suffix(".exe")

seq = 0

def rpc(method, params, notify=False):
    global seq
    seq += 1
    msg = {"jsonrpc":"2.0","method":method,"params":params}
    if not notify:
        msg["id"] = seq
    proc.stdin.write(json.dumps(msg) + "\n")
    proc.stdin.flush()
    if not notify:
        result = json.loads(proc.stdout.readline())
        assert result.get("id") == seq and "result" in result, result
        return result["result"]

def call(name, fail=False, **args):
    res = rpc("tools/call", {"name":name,"arguments":args})
    assert bool(res.get("isError")) == fail, res
    data = res["structuredContent"]
    assert data["ok"] != fail
    return data if fail else data["sonuc"]


with subprocess.Popen([exe,root/"runs",root/"rules.toml"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,encoding="utf-8") as proc:
    rpc("initialize",{"protocolVersion":"2025-11-25","clientInfo":{"name":"servo8","version":"1"},"capabilities":{}})
    rpc("notifications/initialized",{},True)
    tools=[t["name"] for t in rpc("tools/list",{})["tools"]]
    lib={p['id']:p for p in call('kutuphane_ara',sorgu='')}
    print(list(lib))
    s=call('kart_olustur',genislik_mm=84,yukseklik_mm=48,katman=2)
    def add(ref,p,blok):
        call('parca_ekle',**s,ref=ref,parca=p,deger=lib[p]['value'],blok=blok)
    add('U1','DOIT_V1_30','controller')
    add('IN1','WIRE_5V','power')
    add('C1','CP_D10_P5','power')
    add('J1','WIRE_UART','serial')
    for i in range(1,9):
        add(f'S{i}','WIRE_SERVO_L' if i<=4 else 'WIRE_SERVO_R',f'bank{i}')
    for i in range(1,12):
        add(f'R{i}','R_0805',f'bank{i}' if i<=8 else 'status')
    for i in range(1,4):
        add(f'D{i}','LED_0805','status')
    def net(name,pins,cls='signal'):
        call('net_bagla',**s,net=name,pinler=pins,sinif=cls)
    net('V5',['IN1.V5','C1.PLUS','U1.VIN']+[f'S{i}.V5' for i in range(1,9)],'power')
    net('GND',['IN1.GND','C1.MINUS','U1.GND_L','U1.GND_R','J1.GND']+[f'S{i}.GND' for i in range(1,9)]+[f'D{i}.K' for i in range(1,4)],'ground')
    for i,gpio in enumerate([32,33,25,26,23,22,21,19,27,14,13],1):
        side=1 if 5<=i<=8 else 2
        net(f'IO{gpio}',[f'U1.IO{gpio}',f'R{i}.{side}'])
        net(f'PWM{i}' if i<=8 else f'LED{i-8}',[f'R{i}.{3-side}',f'S{i}.SIG' if i<=8 else f'D{i-8}.A'])
    net('RX2',['U1.IO16','J1.RX'])
    net('TX2',['U1.IO17','J1.TX'])
    spec=call('netlist_dogrula',**s)
    layout=call('yerlestir',**s)
    print(layout)
    assert call('drc_calistir',**s)['hatalar']
    call('yol_ciz',**s)
    assert not call('drc_calistir',**s)['hatalar']
    print(call('puan_al',**s))
    if '--test' not in sys.argv:
        preview=call('onizleme',**s)
        result=call('disa_aktar',**s)
        dest=Path(result["output"])
        for name,data in preview.items():
            ET.fromstring(data)
            assert (dest/(name+'.svg')).read_text('utf8')==data
        for name,data in [('netlist',spec),('parts',list(lib.values())),('tools',tools),('placement',layout)]:
            (dest/(name+'.json')).write_text(json.dumps(data,ensure_ascii=False,indent=2),'utf8')
        (root/'latest.txt').write_text(str(dest),'utf8')
        print(dest)
    proc.stdin.close()
