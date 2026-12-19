"""Record two clips from the disposable QEMU display on a private QMP socket."""
import json
from pathlib import Path
import socket
import subprocess
import time

out = Path("clips")
out.mkdir(exist_ok=True)
scratch = Path("walk")
frame = (scratch / "video.ppm").resolve()
sock = socket.socket(socket.AF_UNIX)
sock.settimeout(10)
for _ in range(600):
    if (scratch / "finished").exists():
        raise SystemExit("VM finished before capture")
    try:
        sock.connect("walk/video.sock")
        break
    except (FileNotFoundError, ConnectionRefusedError):
        time.sleep(0.1)
else:
    raise SystemExit("No QMP socket")
stream = sock.makefile("rb")
assert "QMP" in json.loads(stream.readline())

def command(name, **args):
    sock.sendall(json.dumps({"execute": name, "arguments": args}).encode() + b"\n")
    while True:
        reply = json.loads(stream.readline())
        if "return" in reply or "error" in reply:
            return "return" in reply

def encode(name):
    return subprocess.Popen([
        "ffmpeg", "-hide_banner", "-loglevel", "error", "-y",
        "-framerate", "8", "-f", "image2pipe", "-vcodec", "ppm", "-i", "-",
        "-vf", "scale=1600:900:force_original_aspect_ratio=decrease,pad=1600:900:(ow-iw)/2:(oh-ih)/2,setsar=1",
        "-c:v", "libx264", "-threads", "2", "-preset", "veryfast", "-crf", "17",
        "-pix_fmt", "yuv420p", "-movflags", "+faststart", str(out / (name + ".mp4"))
    ], stdin=subprocess.PIPE)

def close(proc):
    proc.stdin.close()
    if proc.wait() != 0:
        raise RuntimeError("video encoder failed")

assert command("qmp_capabilities")
writer = None
current = None
serial = scratch / "serial.raw.log"
try:
    while not (scratch / "finished").exists():
        start = time.monotonic()
        log = serial.read_bytes() if serial.exists() else b""
        if b"alo-sessiond: a desktop is running" in log:
            name = "02-desktop"
        elif any(Path("the-walk").glob("*-the-name-typed.*")):
            name = None
        elif b"the sign-in screen is going up" in log:
            name = "01-first-start"
        else:
            name = None
        if current != name:
            if writer:
                close(writer)
                writer = None
            current = name
        if name and command("screendump", filename=str(frame)):
            if not writer:
                writer = encode(name)
            writer.stdin.write(frame.read_bytes())
        time.sleep(max(0, 0.125 - (time.monotonic() - start)))
except (ConnectionError, json.JSONDecodeError):
    print("QEMU display closed")
finally:
    if writer:
        close(writer)
