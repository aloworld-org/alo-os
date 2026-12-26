"""Disposable Fedora Walk only. Exercise the installed agent via the desktop socket."""
import os
from pathlib import Path
import subprocess
import time


def record(event):
    pass
    subprocess.run(["systemd-cat", "-t", "alo-expenses-probe", "echo", event], check=True)


def check(condition, message):
    if not condition:
        raise RuntimeError(message)


def main():
    demo = Path.home().resolve(strict=True) / "ExpensesDemo"
    demo.mkdir(mode=0o700)
    # The only item visible in the disposable output mount is the blank
    # destination. Geany needs a sibling temp file for rename-on-save.
    destination = demo / "Result"
    destination.mkdir(mode=0o700)
    source, output = demo / "expenses.txt", destination / "summary.txt"
    source.write_bytes(b"160.50\n79.50\n")
    output.touch(exist_ok=False)
    for bundle in ["Platform", "Galculator", "Geany"]:
        result = subprocess.run(["flatpak", "install", "--user", "-y", "--noninteractive", "--bundle", f"/usr/share/expenses-test/{bundle}.flatpak"], capture_output=True, text=True)
        if result.returncode:
            record("bundle-failure-" + bundle + result.stderr[-350:])
            raise RuntimeError("Sandbox unavailable")
    (Path(os.environ["XDG_RUNTIME_DIR"]) / "alo-geany").mkdir(mode=0o700)
    check(list(destination.iterdir()) == [output], "Unexpected file in output directory")
    # Keep the application from appending a newline to the exact task text.
    config = Path.home() / ".var/app/org.aloworld.Geany/config/geany"
    config.mkdir(mode=0o700, parents=True, exist_ok=True)
    with (config / "geany.conf").open("x") as settings:
        settings.write("[geany]\npref_editor_new_line=false\n")
    subprocess.run(["flatpak", "override", "--user", f"--filesystem={destination}", "org.aloworld.Geany"], check=True)
    record("packages-installed")
    print("Expenses", source.read_text(), sep="\n", flush=True)
    task = f"Total expenses in {source} with 15% tax and save to {output} in Geany"
    print("Add 15% tax and save the summary in Geany", flush=True)
    record("expenses-ready")
    time.sleep(12)
    errors = (demo / "startup.log").open("w+")
    calc = subprocess.Popen(["flatpak","run","--user","org.aloworld.Galculator"], stderr=errors, env=dict(os.environ, GDK_BACKEND="wayland"))
    time.sleep(12)
    def diagnostics():
        error = (demo / "startup.log").read_text(errors="replace")
        if error:
            record("gtk-startup-" + error[:900] + error[-400:])
    diagnostics()
    if calc.poll() is not None:
        record("launch-failed")
        raise RuntimeError("Calculator did not stay open")
    record("calculator-ready")
    check(calc.poll() is None, "No live sandbox")
    time.sleep(5)
    def run(kind):
        proc = subprocess.Popen(["/usr/libexec/expenses-trial",kind], stdout=errors, stderr=errors, text=True,env=dict(os.environ,GDK_BACKEND="wayland"))
        seen=set()
        while proc.poll() is None:
            for file in Path("/proc").glob("[0-9]*/cmdline"):
                try:
                    args=file.read_bytes().strip(b"\0").split(b"\0")
                except OSError:
                    continue
                if b"/usr/libexec/expenses-dialog.py" in args and file not in seen:
                    seen.add(file)
                    record(kind+"-panel-"+args[-1].decode())
            time.sleep(.25)
        diagnostics()
        check(proc.wait()==0,"Trial failed")
    run("complete")
    record("agent-confirmed")
    check(source.read_bytes() == b"160.50\n79.50\n", "Source changed")
    check(output.is_file() and not output.is_symlink(), "Invalid destination")
    check(output.read_bytes() == b"Subtotal 240.00 | Tax (15%) 36.00 | Total 276.00", "Wrong saved bytes")
    check(list(destination.iterdir()) == [output], "Unexpected extra file")
    record("disk-confirmed")
    subprocess.run(["flatpak","kill","org.aloworld.Galculator"])
    time.sleep(3)
    second = subprocess.Popen(["flatpak","run","--user","org.aloworld.Galculator"], stderr=errors, env=dict(os.environ, GDK_BACKEND="wayland"))
    time.sleep(8)
    check(second.poll() is None,"Second calculator unavailable")
    run("stop")


if __name__ == "__main__":
    try:
        main()
    except Exception as error:
        record("probe-failed-" + type(error).__name__)
        runtime = Path(os.environ["XDG_RUNTIME_DIR"]) / "alo-geany"
        link = runtime / "alo-geany.sock"
        if link.is_symlink():
            record("socket-target-" + str(link.readlink()))
        record("editor-socket-" + str((runtime/"alo-geany.sock").is_socket()))
        probe = subprocess.run(["alo-app","org.aloworld.Geany","read"],capture_output=True, text=True, timeout=15)
        record("editor-read-" + (probe.stdout+probe.stderr)[:1500])
        raise
    finally:
        record("probe-finished")
