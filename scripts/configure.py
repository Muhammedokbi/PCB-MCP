"""Connect the built stdio server to this Codex project and Claude Desktop on Windows."""
from pathlib import Path
import json
import os
import tomllib
import shutil
import time
import subprocess

root = Path(__file__).resolve().parents[1]
exe = root / "target/release/pcb-mcp.exe"
if not exe.is_file():
    raise SystemExit("Run cargo build --workspace --release first")
# Install a separate copy so rebuilding does not overwrite a running MCP server.
binary = root / "local/bin/pcb-mcp.exe"
binary.parent.mkdir(parents=True,exist_ok=True)
if not binary.exists() or binary.read_bytes() != exe.read_bytes():
    shutil.copyfile(exe,binary)
server = dict(command=str(binary),args=[str(root/"output"),str(root/"rules.toml")])
codex = root / ".codex/config.toml"
codex.parent.mkdir(exist_ok=True)
s = codex.read_text("utf-8") if codex.exists() else ""
previous = tomllib.loads(s).get("mcp_servers",{}).get("pcb_ai")
if previous is None:
    s += "\n[mcp_servers.pcb_ai]\n" + "".join(f"{k} = {json.dumps(v,ensure_ascii=False)}\n" for k,v in server.items())
    assert tomllib.loads(s)["mcp_servers"]["pcb_ai"] == server
    codex.write_text(s,"utf-8")
elif previous != server:
    raise SystemExit("Existing Codex pcb_ai entry differs")
print("Codex",codex)
candidates = [*Path(os.environ["LOCALAPPDATA"]).glob("Claude-Data/claude_*/claude_desktop_config.json"),
              Path(os.environ["APPDATA"])/"Claude/claude_desktop_config.json"]
files = [p for p in candidates if p.is_file()]
if len(files)!=1:
    raise SystemExit("Claude Desktop configuration path ambiguous or absent")
claude = files[0]
raw = claude.read_bytes()
data = json.loads(raw)
servers = data.setdefault("mcpServers",{})
if "pcb_ai" not in servers:
    servers["pcb_ai"] = server
    backup = claude.with_suffix(f".json.{time.time_ns()}.bak")
    with backup.open("xb") as f:
        f.write(raw)
    encoded = json.dumps(data,ensure_ascii=False,indent=2).encode("utf-8")
    assert json.loads(encoded)==data
    if claude.read_bytes()!=raw:
        raise SystemExit("Configuration changed during install, rerun")
    temp = claude.with_suffix(f".{time.time_ns()}.tmp")
    temp.write_bytes(encoded)
    temp.replace(claude)
    print("Backup",backup)
elif servers["pcb_ai"]!=server:
    raise SystemExit("Existing Claude pcb_ai entry differs")
print("Claude",claude)
for client in (tomllib.loads(codex.read_text("utf-8"))["mcp_servers"],json.loads(claude.read_bytes())["mcpServers"]):
    entry = client["pcb_ai"]
    req = dict(jsonrpc="2.0",id=1,method="initialize",params=dict(protocolVersion="2025-11-25",clientInfo=dict(name="config-test",version="1"),capabilities={}))
    proc = subprocess.Popen([entry["command"],*entry["args"]],stdin=subprocess.PIPE,stdout=subprocess.PIPE,cwd=root.parent)
    try:
        proc.stdin.write(json.dumps(req).encode()+b"\n")
        proc.stdin.flush()
        assert "tools" in json.loads(proc.stdout.readline())["result"]["capabilities"]
    finally:
        proc.stdin.close()
        proc.wait(timeout=10)
print("Both configuration commands initialized successfully.")

