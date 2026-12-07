package com.sonora.player.data

import java.io.File

/** Каталоги приложения: %APPDATA%\Sonora на Windows, $XDG_DATA_HOME/sonora (~/.local/share/sonora) на Linux. */
object AppDirs {
    private val os = System.getProperty("os.name").orEmpty().lowercase()
    val isWindows = os.startsWith("windows")
    val isLinux = os.contains("linux")

    val data: File by lazy {
        val home = System.getProperty("user.home")
        val dir = when {
            isWindows -> File(System.getenv("APPDATA") ?: home, "Sonora")
            os.contains("mac") -> File(home, "Library/Application Support/Sonora")
            else -> File(System.getenv("XDG_DATA_HOME")?.takeIf { it.isNotBlank() } ?: "$home/.local/share", "sonora")
        }
        dir.apply { mkdirs() }
    }

    /** Папка «Музыка» пользователя: учитывает XDG_MUSIC_DIR из ~/.config/user-dirs.dirs. */
    val music: File by lazy {
        val home = System.getProperty("user.home")
        if (!isWindows) {
            val cfg = File(System.getenv("XDG_CONFIG_HOME")?.takeIf { it.isNotBlank() } ?: "$home/.config", "user-dirs.dirs")
            runCatching {
                cfg.readLines().firstOrNull { it.startsWith("XDG_MUSIC_DIR=") }
                    ?.substringAfter('=')?.trim('"')?.replace("\$HOME", home)
                    ?.let(::File)
            }.getOrNull()?.let { return@lazy it }
        }
        File(home, "Music")
    }
}

/** Убирает из ссылки токен сессии NAS, чтобы он не попадал в журнал. */
fun String.redactSecrets(): String = replace(Regex("([?&](_sid|passwd|client_id)=)[^&\\s]+"), "$1***")
