package com.sonora.player

import androidx.compose.runtime.Composable
import androidx.compose.ui.ImageComposeScene
import androidx.compose.ui.unit.Density
import androidx.compose.ui.use
import com.sonora.player.data.Store
import com.sonora.player.player.AudioPlayer
import com.sonora.player.ui.DefaultAccentDark
import com.sonora.player.ui.LoginScreen
import com.sonora.player.ui.MainShell
import com.sonora.player.ui.SonoraTheme
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.delay
import org.jetbrains.skia.EncodedImageFormat
import java.io.File

/** Рендерит скриншоты экранов без окна — для README и визуальной проверки. */
fun main(args: Array<String>) {
    val out = File(args.firstOrNull() ?: "screenshots").apply { mkdirs() }
    AudioPlayer.initPlatform()
    val app = AppState(Store(), AudioPlayer(0.5f))
    fun shot(name: String, dark: Boolean, times: List<Long> = listOf(0, 200, 600, 1200, 2500), content: @Composable () -> Unit) {
        ImageComposeScene(1320, 860, Density(1f)) { SonoraTheme(dark, DefaultAccentDark) { content() } }.use { scene ->
            var img = scene.render(0)
            times.forEach { t -> img = scene.render(t * 1_000_000) }
            File(out, "$name.png").writeBytes(img.encodeToData(EncodedImageFormat.PNG)!!.bytes)
            println("saved $name.png")
        }
    }
    runBlocking {
        app.logout()
        delay(300)
        shot("login", dark = true) { LoginScreen(app) }
        app.startDemo()
        delay(1500)
        app.play(app.songs, 2)
        delay(500)
        shot("home-dark", dark = true) { MainShell(app) }
        shot("home-light", dark = false) { MainShell(app) }
        app.queueOpen = true
        app.select(Section.Songs)
        delay(300)
        shot("songs-queue", dark = true) { MainShell(app) }
        app.queueOpen = false
        app.nowPlayingOpen = true
        shot("now-playing", dark = true) { MainShell(app) }
    }
    app.player.shutdown()
    kotlin.system.exitProcess(0)
}
