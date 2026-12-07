#!/usr/bin/env bash
# Устанавливает Sonora для текущего пользователя (без root):
#   ~/.local/opt/sonora   — приложение
#   ~/.local/bin/sonora   — команда запуска
#   ярлык в меню приложений и иконка
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
prefix="${PREFIX:-$HOME/.local}"
dest="$prefix/opt/sonora"

echo "Установка Sonora в $dest"
rm -rf "$dest"
mkdir -p "$dest" "$prefix/bin" "$prefix/share/applications" "$prefix/share/icons/hicolor/256x256/apps"
cp -a "$here/Sonora/." "$dest/"
ln -sf "$dest/bin/Sonora" "$prefix/bin/sonora"
cp "$here/sonora.png" "$prefix/share/icons/hicolor/256x256/apps/sonora.png"
sed "s|@EXEC@|$dest/bin/Sonora|" "$here/sonora.desktop" > "$prefix/share/applications/sonora.desktop"
command -v update-desktop-database >/dev/null && update-desktop-database "$prefix/share/applications" || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q "$prefix/share/icons/hicolor" 2>/dev/null || true

# JavaFX Media декодирует MP3/AAC через libavcodec версий 54–60 (ffmpeg 1.x–6.x).
found=""
for v in 60 59 58 57 56 55 54; do
    for d in /usr/lib /usr/lib64 /usr/lib/x86_64-linux-gnu /usr/lib/aarch64-linux-gnu; do
        [ -e "$d/libavcodec.so.$v" ] && found="$v" && break 2
    done
done
if [ -z "$found" ]; then
    echo
    echo "Внимание: не найден совместимый libavcodec (версии 54–60) — без него MP3/AAC не играют."
    echo "  Arch / CachyOS:  sudo pacman -S ffmpeg4.4"
    echo "  Debian / Ubuntu: sudo apt install libavcodec60   (или libavcodec59/58)"
fi
echo "Готово. Запуск: sonora  (или через меню приложений)"
case ":$PATH:" in *":$prefix/bin:"*) ;; *) echo "Добавьте $prefix/bin в PATH, чтобы запускать командой sonora." ;; esac
