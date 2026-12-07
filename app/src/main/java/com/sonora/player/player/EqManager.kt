package com.sonora.player.player

import android.media.audiofx.Equalizer
import android.util.Log

/**
 * Системный эквалайзер, подключённый к аудиосессии плеера.
 * Уровни хранятся в миллибелах (например -1500..1500 = -15..+15 дБ).
 */
object EqManager {
    private var eq: Equalizer? = null
    private var attachedSession = 0

    /** Число полос и их частоты зависят от устройства — читаем из самого эквалайзера. */
    var bandCount: Int = 5
        private set
    var bandFreqs: List<String> = emptyList()
        private set
    var minLevel: Int = -1500
        private set
    var maxLevel: Int = 1500
        private set

    /** Подключает эквалайзер к аудиосессии. Вызывается при старте воспроизведения. */
    fun attach(sessionId: Int) {
        if (sessionId == 0 || sessionId == attachedSession) return
        release()
        runCatching {
            val e = Equalizer(0, sessionId)
            eq = e
            attachedSession = sessionId
            bandCount = e.numberOfBands.toInt()
            minLevel = e.bandLevelRange[0].toInt()
            maxLevel = e.bandLevelRange[1].toInt()
            bandFreqs = (0 until bandCount).map { band ->
                val hz = e.getCenterFreq(band.toShort()) / 1000
                if (hz >= 1000) "${hz / 1000}К" else "${hz}Гц"
            }
        }.onFailure { Log.w("EqManager", "equalizer unavailable: ${it.message}") }
    }

    fun apply(enabled: Boolean, bands: List<Int>) {
        val e = eq ?: return
        runCatching {
            e.enabled = enabled
            if (enabled) {
                for (b in 0 until bandCount) {
                    val level = bands.getOrNull(b) ?: continue
                    e.setBandLevel(b.toShort(), level.coerceIn(minLevel, maxLevel).toShort())
                }
            }
        }
    }

    /** Уровни, которые реально стоят в системе (для первичного заполнения UI). */
    fun currentBands(): List<Int> {
        val e = eq ?: return emptyList()
        return runCatching { (0 until bandCount).map { e.getBandLevel(it.toShort()).toInt() } }.getOrDefault(emptyList())
    }

    fun release() {
        runCatching { eq?.release() }
        eq = null
        attachedSession = 0
    }
}
