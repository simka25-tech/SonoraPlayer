package com.sonora.player.data

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import java.io.File
import java.io.FileOutputStream
import java.net.HttpURLConnection
import java.net.URI

/** Информация о доступном обновлении из релизов GitHub. */
data class UpdateInfo(
    val version: String,
    val notes: String,
    val assetUrl: String,
    val assetName: String,
    val sizeBytes: Long,
)

object UpdateChecker {
    private const val RELEASES_API = "https://api.github.com/repos/simka25-tech/SonoraPlayer/releases/latest"
    private val json = Json { ignoreUnknownKeys = true }

    val isWindows = System.getProperty("os.name").lowercase().contains("win")

    /** Имя нужного архива для текущей платформы. */
    val assetSuffix: String get() = if (isWindows) "-windows-x86_64.zip" else "-linux-x86_64.tar.gz"

    suspend fun check(currentVersion: String): UpdateInfo? = withContext(Dispatchers.IO) {
        runCatching {
            val conn = URI(RELEASES_API).toURL().openConnection() as HttpURLConnection
            conn.connectTimeout = 8_000
            conn.readTimeout = 8_000
            conn.setRequestProperty("Accept", "application/vnd.github+json")
            val body = conn.inputStream.bufferedReader().readText()
            conn.disconnect()
            val release = json.parseToJsonElement(body).jsonObject
            val tag = release["tag_name"]?.jsonPrimitive?.content.orEmpty().removePrefix("v")
            if (!isNewer(tag, currentVersion)) return@runCatching null
            val notes = release["body"]?.jsonPrimitive?.content.orEmpty()
            val assets = release["assets"]?.jsonArray ?: return@runCatching null
            val asset = assets.map { it.jsonObject }.firstOrNull {
                it["name"]?.jsonPrimitive?.content?.endsWith(assetSuffix) == true
            } ?: return@runCatching null
            UpdateInfo(
                version = tag,
                notes = notes,
                assetUrl = asset["browser_download_url"]!!.jsonPrimitive.content,
                assetName = asset["name"]!!.jsonPrimitive.content,
                sizeBytes = asset["size"]?.jsonPrimitive?.content?.toLongOrNull() ?: 0L,
            )
        }.getOrNull()
    }

    /** Сравнение версий вида 1.4.1: true, если [remote] новее [current]. */
    fun isNewer(remote: String, current: String): Boolean {
        fun parts(v: String) = v.removePrefix("v").split('.').map { it.filter(Char::isDigit).toIntOrNull() ?: 0 }
        val r = parts(remote)
        val c = parts(current)
        for (i in 0 until maxOf(r.size, c.size)) {
            val rv = r.getOrElse(i) { 0 }
            val cv = c.getOrElse(i) { 0 }
            if (rv != cv) return rv > cv
        }
        return false
    }

    /** Скачивает архив обновления с отчётом о прогрессе (0..1). */
    suspend fun download(info: UpdateInfo, destDir: File, onProgress: (Float) -> Unit): File? = withContext(Dispatchers.IO) {
        runCatching {
            destDir.mkdirs()
            val out = File(destDir, info.assetName)
            val conn = URI(info.assetUrl).toURL().openConnection() as HttpURLConnection
            conn.connectTimeout = 10_000
            conn.readTimeout = 15_000
            conn.instanceFollowRedirects = true
            val total = conn.contentLengthLong.takeIf { it > 0 } ?: info.sizeBytes
            conn.inputStream.use { input ->
                FileOutputStream(out).use { fos ->
                    val buf = ByteArray(64 * 1024)
                    var read = 0L
                    while (true) {
                        val n = input.read(buf)
                        if (n < 0) break
                        fos.write(buf, 0, n)
                        read += n
                        if (total > 0) onProgress((read.toFloat() / total).coerceIn(0f, 1f))
                    }
                }
            }
            conn.disconnect()
            onProgress(1f)
            out
        }.getOrNull()
    }

    /**
     * Устанавливает скачанный tar.gz поверх текущей установки в ~/.local/opt/sonora (Linux).
     * Возвращает true, если установка прошла и нужен перезапуск.
     */
    suspend fun installLinux(archive: File): Boolean = withContext(Dispatchers.IO) {
        runCatching {
            val target = File(System.getProperty("user.home"), ".local/opt/sonora")
            if (!target.isDirectory) return@runCatching false
            val tmp = createTempDir("sonora-update")
            ProcessBuilder("tar", "-xzf", archive.absolutePath, "-C", tmp.absolutePath)
                .start().waitFor()
            val inner = tmp.listFiles()?.firstOrNull { it.isDirectory } ?: return@runCatching false
            // Копируем поверх bin и lib: старые jar заменяются новыми.
            listOf("bin", "lib").forEach { part ->
                val srcDir = File(inner, part)
                if (srcDir.isDirectory) {
                    ProcessBuilder("cp", "-rf", srcDir.absolutePath + "/.", File(target, part).absolutePath)
                        .start().waitFor()
                }
            }
            tmp.deleteRecursively()
            true
        }.getOrDefault(false)
    }
}
