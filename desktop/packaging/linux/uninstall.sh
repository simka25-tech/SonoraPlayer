#!/usr/bin/env bash
# Удаляет Sonora, установленную install.sh. Настройки и загрузки не трогает:
# ~/.local/share/sonora (настройки, история) и ~/Music/Sonora (скачанные треки).
set -euo pipefail
prefix="${PREFIX:-$HOME/.local}"
rm -rf "$prefix/opt/sonora"
rm -f "$prefix/bin/sonora" "$prefix/share/applications/sonora.desktop" "$prefix/share/icons/hicolor/256x256/apps/sonora.png"
command -v update-desktop-database >/dev/null && update-desktop-database "$prefix/share/applications" || true
echo "Sonora удалена."
