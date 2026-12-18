"""Black-box stdio test, Python 3.11+, no additional dependencies."""
from pathlib import Path
import json
import subprocess
import tempfile
import sys
import xml.etree.ElementTree as ET

root = Path(__file__).resolve().parents[1]
exe = root / "target/release/pcb-mcp"
if sys.platform == "win32":
    exe = exe.with_suffix(".exe")
spec = json.loads((root / "examples/pil-buton-led.json").read_text("utf-8"))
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

with tempfile.TemporaryDirectory() as temp:
    with subprocess.Popen([exe,temp,root/"rules.toml"], stdin=subprocess.PIPE,stdout=subprocess.PIPE,
                          text=True, encoding="utf-8") as proc:
        rpc("initialize",{"protocolVersion":"2025-11-25","clientInfo":{"name":"pcb-smoke","version":"1"},"capabilities":{}})
        rpc("notifications/initialized",{},True)
        assert len(rpc("tools/list",{})["tools"]) == 12
        assert len(call("kutuphane_ara",sorgu=""))==4
        session = call("kart_olustur")
        call("disa_aktar",True,**session)
        for c in spec["components"]:
            call("parca_ekle",**session,ref=c["ref"],parca=c["part"],deger=c["value"],blok=c["block"])
        call("net_bagla",True,**session,net="V",sinif="power",pinler=["BT1.+","SW1.8"])
        for n in spec["nets"]:
            call("net_bagla",**session,net=n["name"],sinif=n["class"],pinler=n["pins"])
        call("netlist_dogrula",**session)
        call("yerlestir",**session)
        assert call("drc_calistir",**session)["hatalar"]
        call("yol_ciz",**session)
        assert not call("drc_calistir",**session)["hatalar"]
        call("puan_al",**session)
        for data in call("onizleme",**session).values():
            ET.fromstring(data)
        saved = call("disa_aktar",**session)
        assert len(list(Path(saved["output"]).iterdir()))==7
        call("devre_tasarla",True,ornek="tanimsiz")
        a = call("devre_tasarla",ornek="pil-buton-led")
        b = call("devre_tasarla",devre={k:spec[k] for k in ("components","nets")})
        assert a["score"]==b["score"]
        for f in a["files"]:
            assert (Path(a["output"])/f).read_bytes()==(Path(b["output"])/f).read_bytes()
        print("MCP OK: 12 tools, validation, sessions, SVG, 7 deterministic outputs")

