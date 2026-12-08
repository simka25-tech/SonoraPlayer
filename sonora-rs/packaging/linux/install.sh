#!/usr/bin/env bash
# Устанавливает Sonora (Rust) для текущего пользователя, без root:
#   ~/.local/opt/sonora   — приложение
#   ~/.local/bin/sonora   — команда запуска
#   ярлык в меню приложений и иконка
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
prefix="${PREFIX:-$HOME/.local}"
dest="$prefix/opt/sonora"

echo "Установка Sonora в $dest"
mkdir -p "$dest/bin" "$prefix/bin" "$prefix/share/applications" "$prefix/share/icons/hicolor/256x256/apps"
cp -a "$here/bin/." "$dest/bin/"
chmod +x "$dest/bin/sonora-bin" "$dest/bin/Sonora" 2>/dev/null || true
ln -sf "$dest/bin/Sonora" "$prefix/bin/sonora"
cp "$here/sonora.png" "$prefix/share/icons/hicolor/256x256/apps/sonora.png" 2>/dev/null || true
sed "s|@EXEC@|$dest/bin/Sonora|" "$here/sonora.desktop" > "$prefix/share/applications/sonora.desktop"
command -v update-desktop-database >/dev/null && update-desktop-database "$prefix/share/applications" || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q "$prefix/share/icons/hicolor" 2>/dev/null || true
echo "Готово. Запуск: sonora  (или через меню приложений)"
case ":$PATH:" in *":$prefix/bin:"*) ;; *) echo "Добавьте $prefix/bin в PATH, чтобы запускать командой sonora." ;; esac
