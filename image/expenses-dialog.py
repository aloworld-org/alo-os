"""Presentation only. Receive private task details on a pipe, never in argv."""
import sys
import gi

gi.require_version("Gtk", "3.0")
from gi.repository import GLib, Gtk, Pango

mode = sys.argv[1]
Gtk.init([])
dialog = Gtk.Dialog(title="Expenses")
dialog.set_border_width(18)
area = dialog.get_content_area()
area.set_spacing(16)
if mode == "progress":
    message = "Calculating and checking your summary…"
    spinner = Gtk.Spinner()
    spinner.start()
    area.pack_start(spinner, False, False, 8)
    dialog.add_button("_Stop", Gtk.ResponseType.CANCEL)
    def update(stream, condition):
        if condition & GLib.IO_HUP:
            dialog.response(Gtk.ResponseType.CLOSE)
            return False
        status = stream.readline().strip()
        label.set_text(status)
        if status.startswith("Waiting for Geany"):
            from pathlib import Path
            (Path.home()/"ExpensesDemo/paused").touch()
        return True

    GLib.io_add_watch(sys.stdin, GLib.IO_IN | GLib.IO_HUP, update)
else:
    message = sys.stdin.read()
    dialog.add_button("Cancel" if mode == "ask" else "Close", Gtk.ResponseType.CANCEL).grab_focus()
    if mode in ("ask", "result"):
        button = dialog.add_button("_Allow task" if mode == "ask" else "_Activity", Gtk.ResponseType.OK)
        button.get_style_context().add_class("suggested-action")
label = Gtk.Label(label=message, xalign=0)
label.set_line_wrap(True)
label.set_line_wrap_mode(Pango.WrapMode.WORD_CHAR)
label.set_max_width_chars(58)
if mode == "activity":
    label.set_width_chars(58)
    dialog.set_title("Activity")
label.set_margin_bottom(16)
if mode == "activity":
    scroll = Gtk.ScrolledWindow()
    scroll.set_policy(Gtk.PolicyType.NEVER, Gtk.PolicyType.AUTOMATIC)
    scroll.set_size_request(530, 320)
    scroll.add(label)
    area.pack_start(scroll, True, True, 8)
else:
    area.pack_start(label, True, True, 8)
# Disposable observer. No button or answer is synthesized here.
import subprocess
def report_focus(*_):
    focused = "yes" if dialog.is_active() else "no"
    subprocess.run(["systemd-cat", "-t", "task-focus", "echo", "expense-focus-"+focused+"-"+mode])
dialog.connect("notify::is-active",report_focus)
dialog.show_all()
report_focus()
if mode == "progress":
    print("ready", flush=True)
response = dialog.run()
if mode == "progress" and response in (Gtk.ResponseType.CANCEL, Gtk.ResponseType.DELETE_EVENT):
    subprocess.run(["systemd-cat", "-t", "task-focus", "echo", "stopped-by-keyboard"])
if mode == "result" and message.startswith("Stopped before saving."):
    subprocess.run(["systemd-cat", "-t", "task-focus", "echo", "confirmed-interruption"])
dialog.destroy()
sys.exit(0 if response == Gtk.ResponseType.OK else 2)
