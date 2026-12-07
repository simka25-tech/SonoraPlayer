package com.sonora.player.data

import android.content.Context
import androidx.datastore.core.DataStore
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.booleanPreferencesKey
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map
import kotlinx.serialization.Serializable
import kotlinx.serialization.decodeFromString
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json

private val Context.dataStore: DataStore<Preferences> by preferencesDataStore(name = "sonora")

@Serializable
data class Session(
    val mode: String,
    val baseUrl: String = "",
    val server: String = "",
    val port: String = "",
    val https: Boolean = false,
    val account: String = "",
    val sid: String = "",
    val trustAll: Boolean = false,
    /** Сохраняется локально для автоматического входа при истечении сессии. */
    val password: String = "",
) {
    companion object {
        const val DEMO = "demo"
        const val NAS = "nas"
    }
}

@Serializable
data class PlayStat(val song: Song, val count: Int, val lastPlayed: Long)

@Serializable
data class Playlist(
    val id: String,
    val name: String,
    val songs: List<Song> = emptyList(),
    val createdAt: Long = 0,
)

enum class ThemeMode { System, Light, Dark }

data class Settings(
    val dynamicColors: Boolean = true,
    val transcode: Boolean = false,
    val themeMode: ThemeMode = ThemeMode.System,
)

class Prefs(context: Context) {
    private val store = context.dataStore
    private val json = Json { ignoreUnknownKeys = true }

    private object K {
        val session = stringPreferencesKey("session")
        val favorites = stringPreferencesKey("favorites")
        val stats = stringPreferencesKey("stats")
        val dynamic = booleanPreferencesKey("dynamic_colors")
        val transcode = booleanPreferencesKey("transcode")
        val theme = stringPreferencesKey("theme")
        val profileName = stringPreferencesKey("profile_name")
        val profileEmoji = stringPreferencesKey("profile_emoji")
        val playlists = stringPreferencesKey("playlists")
        val crossfade = stringPreferencesKey("crossfade_sec")
        val eqBands = stringPreferencesKey("eq_bands")
        val eqEnabled = booleanPreferencesKey("eq_enabled")
    }

    // --- Профиль (локальный, хранится на устройстве) ---
    val profileName: Flow<String> = store.data.map { it[K.profileName].orEmpty() }
    val profileEmoji: Flow<String> = store.data.map { it[K.profileEmoji].orEmpty() }

    suspend fun setProfile(name: String, emoji: String) {
        store.edit {
            it[K.profileName] = name.trim()
            it[K.profileEmoji] = emoji
        }
    }

    val session: Flow<Session?> = store.data.map { p ->
        p[K.session]?.let { runCatching { json.decodeFromString<Session>(it) }.getOrNull() }
    }

    suspend fun saveSession(s: Session?) {
        store.edit { if (s == null) it.remove(K.session) else it[K.session] = json.encodeToString(s) }
    }

    val favorites: Flow<List<Song>> = store.data.map { decodeSongs(it[K.favorites]) }

    suspend fun toggleFavorite(song: Song) {
        store.edit { p ->
            val list = decodeSongs(p[K.favorites]).toMutableList()
            if (!list.removeAll { it.id == song.id }) list.add(0, song)
            p[K.favorites] = json.encodeToString(list)
        }
    }

    /** История и статистика прослушиваний. */
    val stats: Flow<List<PlayStat>> = store.data.map { decodeStats(it[K.stats]) }

    suspend fun recordPlay(song: Song) {
        store.edit { p ->
            val now = System.currentTimeMillis()
            val list = decodeStats(p[K.stats]).toMutableList()
            val i = list.indexOfFirst { it.song.id == song.id }
            if (i >= 0) list[i] = list[i].copy(song = song, count = list[i].count + 1, lastPlayed = now)
            else list.add(PlayStat(song, 1, now))
            val trimmed = list.sortedByDescending { it.lastPlayed }.take(300)
            p[K.stats] = json.encodeToString(trimmed)
        }
    }

    suspend fun clearStats() {
        store.edit { it.remove(K.stats) }
    }

    suspend fun removeFavorite(songId: String) {
        store.edit { p ->
            val list = decodeSongs(p[K.favorites]).filterNot { it.id == songId }
            p[K.favorites] = json.encodeToString(list)
        }
    }

    suspend fun removeStat(songId: String) {
        store.edit { p ->
            val list = decodeStats(p[K.stats]).filterNot { it.song.id == songId }
            p[K.stats] = json.encodeToString(list)
        }
    }

    // --- Плейлисты (локальные, хранятся на устройстве) ---
    val playlists: Flow<List<Playlist>> = store.data.map { decodePlaylists(it[K.playlists]) }

    private suspend fun savePlaylists(list: List<Playlist>) {
        store.edit { it[K.playlists] = json.encodeToString(list) }
    }

    suspend fun createPlaylist(name: String): Playlist {
        val pl = Playlist(
            id = "pl_" + System.currentTimeMillis().toString(36),
            name = name.trim().ifBlank { "Плейлист" },
            createdAt = System.currentTimeMillis(),
        )
        store.edit { p ->
            val list = decodePlaylists(p[K.playlists]).toMutableList()
            list.add(0, pl)
            p[K.playlists] = json.encodeToString(list)
        }
        return pl
    }

    suspend fun renamePlaylist(id: String, name: String) {
        store.edit { p ->
            val list = decodePlaylists(p[K.playlists]).map {
                if (it.id == id) it.copy(name = name.trim().ifBlank { it.name }) else it
            }
            p[K.playlists] = json.encodeToString(list)
        }
    }

    suspend fun deletePlaylist(id: String) {
        store.edit { p ->
            p[K.playlists] = json.encodeToString(decodePlaylists(p[K.playlists]).filterNot { it.id == id })
        }
    }

    suspend fun addToPlaylist(id: String, song: Song) {
        store.edit { p ->
            val list = decodePlaylists(p[K.playlists]).map {
                if (it.id == id && it.songs.none { s -> s.id == song.id }) it.copy(songs = it.songs + song) else it
            }
            p[K.playlists] = json.encodeToString(list)
        }
    }

    suspend fun removeFromPlaylist(id: String, songId: String) {
        store.edit { p ->
            val list = decodePlaylists(p[K.playlists]).map {
                if (it.id == id) it.copy(songs = it.songs.filterNot { s -> s.id == songId }) else it
            }
            p[K.playlists] = json.encodeToString(list)
        }
    }

    suspend fun removeSongEverywhere(songId: String) {
        store.edit { p ->
            val list = decodePlaylists(p[K.playlists]).map {
                it.copy(songs = it.songs.filterNot { s -> s.id == songId })
            }
            p[K.playlists] = json.encodeToString(list)
        }
    }

    private fun decodePlaylists(raw: String?): List<Playlist> =
        raw?.let { runCatching { json.decodeFromString<List<Playlist>>(it) }.getOrNull() } ?: emptyList()

    val settings: Flow<Settings> = store.data.map {
        Settings(
            dynamicColors = it[K.dynamic] ?: true,
            transcode = it[K.transcode] ?: false,
            themeMode = ThemeMode.entries.firstOrNull { m -> m.name == it[K.theme] } ?: ThemeMode.System,
        )
    }

    suspend fun setThemeMode(mode: ThemeMode) {
        store.edit { it[K.theme] = mode.name }
    }

    suspend fun setDynamicColors(value: Boolean) {
        store.edit { it[K.dynamic] = value }
    }

    suspend fun setTranscode(value: Boolean) {
        store.edit { it[K.transcode] = value }
    }


    private fun decodeSongs(raw: String?): List<Song> =
        raw?.let { runCatching { json.decodeFromString<List<Song>>(it) }.getOrNull() }.orEmpty()

    // --- Кроссфейд (секунды затухания, 0 = выключен) ---
    val crossfadeSec: Flow<Int> = store.data.map { it[K.crossfade]?.toIntOrNull() ?: 0 }

    suspend fun setCrossfade(sec: Int) {
        store.edit { it[K.crossfade] = sec.toString() }
    }

    // --- Эквалайзер: включён + уровни полос в миллибелах ---
    val eqEnabled: Flow<Boolean> = store.data.map { it[K.eqEnabled] ?: false }
    val eqBands: Flow<List<Int>> = store.data.map { p ->
        p[K.eqBands]?.split(',')?.mapNotNull { it.toIntOrNull() } ?: emptyList()
    }

    suspend fun setEq(enabled: Boolean, bands: List<Int>) {
        store.edit {
            it[K.eqEnabled] = enabled
            it[K.eqBands] = bands.joinToString(",")
        }
    }

    private fun decodeStats(raw: String?): List<PlayStat> =
        raw?.let { runCatching { json.decodeFromString<List<PlayStat>>(it) }.getOrNull() }.orEmpty()
}
