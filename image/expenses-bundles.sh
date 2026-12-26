#!/bin/bash
# Local, disposable bundles from this Fedora build's installed RPMs.
set -eu
base=$(mktemp -d)
cd "$base"
mkdir -p runtime/usr/{bin,lib64,etc,share} runtime/files /usr/share/expenses-test
printf '[Runtime]\nname=org.aloworld.Platform\nruntime=org.aloworld.Platform/x86_64/stable\nsdk=org.aloworld.Platform/x86_64/stable\n' > runtime/metadata
cp /usr/bin/{bash,galculator,geany,flatpak-spawn,prlimit} runtime/usr/bin/
ln -s bash runtime/usr/bin/sh
# Glycin clears the environment. Restore the original Flatpak runtime
# location so its sandbox helper can reach the filtered session bus.
mv runtime/usr/bin/flatpak-spawn runtime/usr/bin/flatpak-spawn.real
cat > runtime/usr/bin/flatpak-spawn <<'SPAWN'
#!/usr/bin/bash
export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR%/alo-geany}"
exec /usr/bin/flatpak-spawn.real "$@"
SPAWN
chmod 755 runtime/usr/bin/flatpak-spawn
mkdir -p runtime/usr/etc/fonts
cp -a /etc/fonts/. runtime/usr/etc/fonts/
test -f runtime/usr/etc/fonts/fonts.conf
cp -a /usr/share/{glib-2.0,galculator,geany,mime} runtime/usr/share/
for directory in fontconfig fonts xkeyboard-config-2 X11 gtk-3.0 icons/hicolor icons/Adwaita; do
    if test -d "/usr/share/$directory"; then mkdir -p "runtime/usr/share/$directory"; cp -a "/usr/share/$directory/." "runtime/usr/share/$directory/"; fi
done
test -f runtime/usr/share/xkeyboard-config-2/rules/evdev
for directory in gdk-pixbuf-2.0 gtk-3.0 gio; do
    if test -d "/usr/lib64/$directory";then cp -a "/usr/lib64/$directory" runtime/usr/lib64/;fi
done
# GTK on Fedora 44 needs the glycin loader descriptions and helper binaries.
for directory in /usr/{libexec,lib64,share}/glycin*; do
    if test -d "$directory"; then cp -a --parents "$directory" runtime/; fi
done
find runtime/usr -iname '*glycin*'
find runtime/usr/bin runtime/usr/lib64 runtime/usr/libexec -type f -exec ldd {} + 2>/dev/null | awk '$3 ~ /^\// {print $3} $1 ~ /^\// {print $1}' |sort -u |while read -r lib;do
    if test -f "$lib"; then cp -L "$lib" runtime/usr/lib64/;fi
done
ls runtime/usr/lib64/{libc.so.6,ld-linux-x86-64.so.2}
flatpak build-export --runtime repo runtime stable
flatpak build-bundle --runtime repo /usr/share/expenses-test/Platform.flatpak org.aloworld.Platform stable
for app in Galculator Geany; do
    id=org.aloworld.$app
    mkdir -p "$app/files/bin" "$app/export/share/applications"
    printf '[Application]\nname=%s\nruntime=org.aloworld.Platform/x86_64/stable\nsdk=org.aloworld.Platform/x86_64/stable\ncommand=start\n[Environment]\nGDK_SCALE=1\nGDK_DPI_SCALE=1\n[Context]\nsockets=wayland;\n' "$id" > "$app/metadata"
    printf '[Desktop Entry]\nType=Application\nName=%s\nExec=start %%F\n' "$app" > "$app/export/share/applications/$id.desktop"
    printf '#!/usr/bin/bash\n' > "$app/files/bin/start"
    if test "$app" = Geany;then
        printf 'filesystems=xdg-run/alo-geany;\n' >> "$app/metadata"
        cat >> "$app/files/bin/start" <<'GEANY'
# Geany creates an absolute symlink to $XDG_RUNTIME_DIR/geany/geany_socket.*.
# Keep both ends within the one private directory shared with this session.
case "$WAYLAND_DISPLAY" in
    /*) ;;
    *) export WAYLAND_DISPLAY="$XDG_RUNTIME_DIR/${WAYLAND_DISPLAY:-wayland-0}" ;;
esac
export XDG_RUNTIME_DIR="$XDG_RUNTIME_DIR/alo-geany"
exec /usr/bin/geany --no-session --no-plugins --socket-file="$XDG_RUNTIME_DIR/alo-geany.sock" "$@"
GEANY
    else
        echo 'exec /usr/bin/galculator' >> "$app/files/bin/start"
    fi
    chmod 755 "$app/files/bin/start"
    flatpak build-export repo "$app" stable
    flatpak build-bundle repo "/usr/share/expenses-test/$app.flatpak" "$id" stable
done
