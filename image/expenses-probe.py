"""Disposable Fedora Walk only. Exercise the installed agent via the desktop socket."""
import os
from pathlib import Path
import socket
import subprocess
import time


def record(event):
    print(event, flush=True)
    subprocess.run(["systemd-cat", "-t", "alo-expenses-probe", "echo", event], check=True)


def check(condition, message):
    if not condition:
        raise RuntimeError(message)


def main():
    demo = Path.home().resolve(strict=True) / "ExpensesDemo"
    demo.mkdir(mode=0o700)
    source, output = demo / "expenses.txt", demo / "summary.txt"
    source.write_bytes(b"160.50\n79.50\n")
    output.touch(exist_ok=False)
    print("Expenses", source.read_text(), sep="\n", flush=True)
    task = f"Total expenses in {source} with 15% tax and save to {output} in Geany"
    print(task, flush=True)
    record("expenses-ready")
    time.sleep(8)
    calc = subprocess.Popen(["/usr/bin/galculator"], env=dict(os.environ, GDK_BACKEND="wayland"))
    time.sleep(8)
    check(calc.poll() is None, "Calculator did not stay open")
    record("calculator-ready")
    time.sleep(6)
    with socket.socket(socket.AF_UNIX) as agent:
        agent.settimeout(180)
        agent.connect("/run/alo-asking/socket")
        agent.sendall((task + '\nalo-earlier:\nalo-this-window:{"title":"galculator","application":"galculator"}\nalo-their-folders:\nalo-full-access:\nalo-their-applications:\nalo-answer-follows:\n').encode())
        with agent.makefile('r') as reply:
            for line in reply:
                if line.strip() and not line.startswith(("{", "[")):
                    record("reply-" + line.strip()[:190])
                if line.strip() == "Expense summary saved and verified on disk.":
                    record("agent-confirmed")
                    break
            else:
                raise RuntimeError("The agent did not confirm the save")
    check(source.read_bytes() == b"160.50\n79.50\n", "Source changed")
    check(output.is_file() and not output.is_symlink(), "Invalid destination")
    check(output.read_bytes() == b"Subtotal 240.00 | Tax (15%) 36.00 | Total 276.00", "Wrong saved bytes")
    record("disk-confirmed")


if __name__ == "__main__":
    try:
        main()
    except Exception as error:
        record("probe-failed-" + type(error).__name__)
        raise
    finally:
        record("probe-finished")
