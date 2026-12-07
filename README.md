# Sonora

Музыкальный плеер для Synology Audio Station с «стеклянным» интерфейсом и плавными анимациями.
Есть версии для **Linux (CachyOS, Arch и другие)**, Windows и Android.

![Главная](docs/screenshots/home-dark.png)

| Сейчас играет | Светлая тема |
|---|---|
| ![Сейчас играет](docs/screenshots/now-playing.png) | ![Светлая тема](docs/screenshots/home-light.png) |

## Linux / CachyOS

Скачайте `sonora-<версия>-linux-x86_64.tar.gz` на странице **Releases**. Java встроена, root не нужен.

```bash
tar xzf sonora-*-linux-x86_64.tar.gz
cd sonora-*-linux-x86_64
./sonora          # запуск без установки
./install.sh      # или установка в ~/.local с ярлыком в меню
```

Для MP3/AAC нужен libavcodec версий 54–60 (JavaFX Media ещё не поддерживает ffmpeg 7+).
На CachyOS/Arch: `sudo pacman -S ffmpeg4.4`.

Удаление: `./uninstall.sh`. Настройки лежат в `~/.local/share/sonora`, скачанные треки — в `~/Music/Sonora`.

## Возможности

- Synology Audio Station: вход по HTTP/HTTPS, 2FA, самоподписанные сертификаты
- Демо-режим без NAS
- Internet Archive и Jamendo: поиск, прослушивание и скачивание музыки под свободными лицензиями
- Библиотека, поиск, избранное, история, очередь с перетаскиванием
- Таймер сна с затуханием, скорость 0.5×–2×, перекодирование на NAS
- Цвет интерфейса подстраивается под обложку играющего трека
- Горячие клавиши; на Windows — глобальные медиаклавиши

## Дизайн

Стеклянные панели парят над живым фоном из размытых цветных пятен; во время воспроизведения фон
мягко пульсирует. Обложка светится и окружена вращающимся ореолом, пункты меню и карточки
появляются каскадом, при наведении по ним пробегает блик, карточки приподнимаются с 3D-наклоном,
счётчики набегают, диалоги размывают интерфейс позади.

## Сборка

Desktop (Linux/Windows), нужен JDK 21:

```bash
cd desktop
./gradlew run                              # запуск из исходников
./packaging/linux/build-tarball.sh         # портативный архив для Linux
./gradlew renderPreview                    # скриншоты экранов без окна
```

Подробнее — в [desktop/README.md](desktop/README.md).

Android: откройте корень проекта в Android Studio (JDK 17 + Android SDK) и выполните
**Build → Build APK(s)**.

## Структура

- `desktop/` — Compose Desktop, звук через JavaFX Media
- `app/` — Android (Jetpack Compose + Media3)
- `.github/workflows/linux.yml` — сборка архива для Linux; при пуше тега `v*` создаётся релиз
