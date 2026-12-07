#!/usr/bin/env bash
# Собирает портативный архив sonora-<версия>-linux-<arch>.tar.gz со встроенной Java.
# Нужен JDK 21: JAVA_HOME=/путь/к/jdk ./packaging/linux/build-tarball.sh
set -euo pipefail
cd "$(dirname "$0")/../.."
version="$(sed -n 's/^version = "\(.*\)"/\1/p' build.gradle.kts)"
arch="$(uname -m)"
build="${SONORA_BUILD_DIR:-$PWD/build}"
./gradlew --no-daemon createDistributable
name="sonora-$version-linux-$arch"
stage="$build/dist/$name"
rm -rf "$stage" && mkdir -p "$stage"
cp -a "$build/compose/binaries/main/app/Sonora" "$stage/Sonora"
cp packaging/linux/install.sh packaging/linux/uninstall.sh packaging/linux/sonora.desktop "$stage/"
cp icon.png "$stage/sonora.png"
cat > "$stage/sonora" <<'SH'
#!/usr/bin/env bash
# Запуск без установки.
exec "$(cd "$(dirname "$0")" && pwd)/Sonora/bin/Sonora" "$@"
SH
chmod +x "$stage/sonora" "$stage/install.sh" "$stage/uninstall.sh"
cat > "$stage/README.txt" <<TXT
Sonora $version для Linux ($arch)

Запуск без установки:   ./sonora
Установка в меню:       ./install.sh       (в ~/.local, root не нужен)
Удаление:               ./uninstall.sh

Для MP3/AAC нужен libavcodec версий 54–60. На Arch/CachyOS: sudo pacman -S ffmpeg4.4
Настройки и история: ~/.local/share/sonora, загрузки: ~/Music/Sonora
TXT
tar -C "$build/dist" -czf "$build/dist/$name.tar.gz" "$name"
( cd "$build/dist" && sha256sum "$name.tar.gz" > "$name.tar.gz.sha256" )
echo "Готово: $build/dist/$name.tar.gz"
