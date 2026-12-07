package com.sonora.player

import android.app.Application
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.sonora.player.data.Album
import com.sonora.player.data.Artist
import com.sonora.player.data.DemoSource
import com.sonora.player.data.MusicSource
import com.sonora.player.data.Net
import com.sonora.player.data.PlayStat
import com.sonora.player.data.SearchResult
import com.sonora.player.data.Session
import com.sonora.player.data.Settings
import com.sonora.player.data.Song
import com.sonora.player.data.SynologyApi
import com.sonora.player.data.SynologyException
import com.sonora.player.data.SynologySource
import com.sonora.player.data.ThemeMode
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.async
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

sealed interface AuthState {
    data object Checking : AuthState
    data object LoggedOut : AuthState
    data object LoggedIn : AuthState
}

sealed interface Screen {
    data object Home : Screen
    data object Search : Screen
    data object Library : Screen
    data object Settings : Screen
    data class AlbumDetail(val album: Album) : Screen
    data class ArtistDetail(val artist: Artist) : Screen
    data class PlaylistDetail(val playlistId: String) : Screen
    data object Stats : Screen
}

enum class SongAction { PlayNext, AddToQueue, ToggleFavorite, GoToAlbum, GoToArtist, DeleteFromNas, AddToPlaylist }

class MainViewModel(app: Application) : AndroidViewModel(app) {
    private val sonora = app as SonoraApp
    val prefs = sonora.prefs
    val player = sonora.player

    var auth by mutableStateOf<AuthState>(AuthState.Checking)
        private set
    var source by mutableStateOf<MusicSource?>(null)
        private set

    // --- Форма входа ---
    var loginServer by mutableStateOf("")
    var loginPort by mutableStateOf("")
    var loginAccount by mutableStateOf("")
    var loginHttps by mutableStateOf(false)
    var loginTrustAll by mutableStateOf(false)
    var needOtp by mutableStateOf(false)
        private set
    var loginLoading by mutableStateOf(false)
        private set
    var loginError by mutableStateOf<String?>(null)
        private set
    var loginErrorTick by mutableIntStateOf(0)
        private set

    // --- Библиотека ---
    var songs by mutableStateOf(emptyList<Song>())
        private set
    var songsTotal by mutableIntStateOf(0)
        private set
    var songsLoading by mutableStateOf(false)
        private set
    var albums by mutableStateOf(emptyList<Album>())
        private set
    var artists by mutableStateOf(emptyList<Artist>())
        private set
    var libraryLoading by mutableStateOf(false)
        private set
    var libraryError by mutableStateOf<String?>(null)
        private set

    val settings: StateFlow<Settings> =
        prefs.settings.stateIn(viewModelScope, SharingStarted.Eagerly, Settings())

    // --- Профиль ---
    val profileName: StateFlow<String> = prefs.profileName.stateIn(viewModelScope, SharingStarted.Eagerly, "")
    val profileEmoji: StateFlow<String> = prefs.profileEmoji.stateIn(viewModelScope, SharingStarted.Eagerly, "")
    val playlists: StateFlow<List<com.sonora.player.data.Playlist>> = prefs.playlists.stateIn(viewModelScope, SharingStarted.Eagerly, emptyList())
    val crossfadeSec: StateFlow<Int> = prefs.crossfadeSec.stateIn(viewModelScope, SharingStarted.Eagerly, 0)
    val eqEnabled: StateFlow<Boolean> = prefs.eqEnabled.stateIn(viewModelScope, SharingStarted.Eagerly, false)
    val eqBands: StateFlow<List<Int>> = prefs.eqBands.stateIn(viewModelScope, SharingStarted.Eagerly, emptyList())

    init {
        // Настройки эквалайзера применяются к звуку при каждом изменении.
        viewModelScope.launch {
            kotlinx.coroutines.flow.combine(eqEnabled, eqBands) { e, b -> e to b }.collect {
                applyEqualizer()
            }
        }
        // Кроссфейд — в плеер.
        viewModelScope.launch {
            crossfadeSec.collect { player.crossfadeSec = it }
        }
    }

    private val sourceFlow = snapshotFlow { source }

    val favorites: StateFlow<List<Song>> = combine(prefs.favorites, sourceFlow) { list, src ->
        if (src == null) emptyList<Song>() else list.filter(src::owns)
    }.stateIn(viewModelScope, SharingStarted.Eagerly, emptyList())

    val favoriteIds: StateFlow<Set<String>> = favorites.map { list -> list.map { it.id }.toSet() }
        .stateIn(viewModelScope, SharingStarted.Eagerly, emptySet())

    val stats: StateFlow<List<PlayStat>> = combine(prefs.stats, sourceFlow) { list, src ->
        if (src == null) emptyList<PlayStat>() else list.filter { src.owns(it.song) }
    }.stateIn(viewModelScope, SharingStarted.Eagerly, emptyList())

    // --- Навигация ---
    val stack = mutableStateListOf<Screen>(Screen.Home)
    var navForward by mutableStateOf(true)
        private set
    val detailSongs = mutableStateMapOf<Screen, List<Song>>()
    var playerExpanded by mutableStateOf(false)

    // --- Поиск ---
    var query by mutableStateOf("")
        private set
    var searchResult by mutableStateOf<SearchResult?>(null)
        private set
    var searching by mutableStateOf(false)
        private set
    private var searchJob: Job? = null

    // --- Всплывающие сообщения ---
    var toast by mutableStateOf<String?>(null)
        private set
    private var toastJob: Job? = null

    init {
        viewModelScope.launch { settings.collect { s -> source?.transcode = s.transcode } }
        viewModelScope.launch { restore() }
    }

    private suspend fun restore() {
        val s = prefs.session.first()
        when {
            s == null -> auth = AuthState.LoggedOut
            s.mode == Session.DEMO -> activate(DemoSource())
            else -> {
                loginServer = s.server
                loginPort = s.port
                loginAccount = s.account
                loginHttps = s.https
                loginTrustAll = s.trustAll
                Net.trustAllCerts = s.trustAll
                try {
                    val api = SynologyApi(s.baseUrl)
                    api.queryInfo()
                    api.sid = s.sid
                    try {
                        api.ping()
                    } catch (e: SynologyException) {
                        if (!e.isSessionError) throw e
                        // Сессия истекла — входим заново сохранённым паролем.
                        if (s.password.isEmpty()) throw e
                        api.login(s.account, s.password, null)
                        prefs.saveSession(s.copy(sid = api.sid.orEmpty()))
                    }
                    activate(SynologySource(api, s.account))
                } catch (e: CancellationException) {
                    throw e
                } catch (e: SynologyException) {
                    loginError = e.message
                    auth = AuthState.LoggedOut
                } catch (e: Exception) {
                    loginError = "Не удалось подключиться к ${s.baseUrl}"
                    auth = AuthState.LoggedOut
                }
            }
        }
    }

    fun login(password: String, otp: String) {
        if (loginLoading) return
        viewModelScope.launch {
            loginLoading = true
            loginError = null
            try {
                Net.trustAllCerts = loginTrustAll
                val base = SynologyApi.normalizeBase(loginServer, loginHttps, loginPort)
                val api = SynologyApi(base)
                api.queryInfo()
                api.login(loginAccount.trim(), password, otp.takeIf { needOtp })
                prefs.saveSession(
                    Session(
                        mode = Session.NAS, baseUrl = base, server = loginServer.trim(), port = loginPort.trim(),
                        https = loginHttps, account = loginAccount.trim(), sid = api.sid.orEmpty(),
                        trustAll = loginTrustAll, password = password,
                    ),
                )
                needOtp = false
                activate(SynologySource(api, loginAccount.trim()))
            } catch (e: CancellationException) {
                throw e
            } catch (e: SynologyException) {
                if (e.code == 403 || e.code == 404) needOtp = true
                showLoginError(e.message)
            } catch (e: IllegalArgumentException) {
                showLoginError(e.message)
            } catch (e: javax.net.ssl.SSLException) {
                showLoginError("Ошибка HTTPS-сертификата. Включите доверие самоподписанным сертификатам")
            } catch (e: Exception) {
                showLoginError("Не удалось подключиться: ${e.localizedMessage ?: e.javaClass.simpleName}")
            } finally {
                loginLoading = false
            }
        }
    }

    private fun showLoginError(message: String?) {
        loginError = message ?: "Ошибка входа"
        loginErrorTick++
    }

    fun startDemo() {
        viewModelScope.launch {
            prefs.saveSession(Session(mode = Session.DEMO))
            loginError = null
            activate(DemoSource())
        }
    }

    private fun activate(src: MusicSource) {
        checkForUpdate()
        src.transcode = settings.value.transcode
        source = src
        stack.clear()
        stack.add(Screen.Home)
        detailSongs.clear()
        auth = AuthState.LoggedIn
        loadLibrary()
    }

    fun logout() {
        viewModelScope.launch {
            val src = source
            player.stopAndClear()
            playerExpanded = false
            prefs.saveSession(null)
            source = null
            songs = emptyList()
            albums = emptyList()
            artists = emptyList()
            songsTotal = 0
            searchResult = null
            query = ""
            auth = AuthState.LoggedOut
            runCatching { src?.logout() }
        }
    }

    fun loadLibrary() {
        val src = source ?: return
        viewModelScope.launch {
            libraryLoading = true
            libraryError = null
            try {
                coroutineScope {
                    val page = async { src.songs(0, PAGE) }
                    val al = async { src.albums() }
                    val ar = async { src.artists() }
                    page.await().let {
                        songs = it.items
                        songsTotal = it.total
                    }
                    albums = al.await()
                    artists = ar.await()
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                handleError(e)
            } finally {
                libraryLoading = false
            }
        }
    }

    fun loadMoreSongs() {
        val src = source ?: return
        if (songsLoading || libraryLoading || songs.size >= songsTotal) return
        viewModelScope.launch {
            songsLoading = true
            try {
                val page = src.songs(songs.size, PAGE)
                val known = songs.map { it.id }.toHashSet()
                songs = songs + page.items.filter { it.id !in known }
                songsTotal = if (page.items.isEmpty()) songs.size else page.total
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                handleError(e)
            } finally {
                songsLoading = false
            }
        }
    }

    private fun handleError(e: Exception) {
        if (e is SynologyException && e.isSessionError) {
            viewModelScope.launch {
                if (silentRelogin()) {
                    loadLibrary()
                } else {
                    loginError = e.message
                    logout()
                }
            }
        } else {
            libraryError = e.localizedMessage ?: "Ошибка загрузки"
        }
    }

    /** Тихий повторный вход сохранённым паролем. true — сессия восстановлена. */
    private suspend fun silentRelogin(): Boolean {
        val src = source as? SynologySource ?: return false
        val s = prefs.session.first() ?: return false
        if (s.password.isEmpty()) return false
        return try {
            src.api.login(s.account, s.password, null)
            prefs.saveSession(s.copy(sid = src.api.sid.orEmpty()))
            true
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            false
        }
    }

    // --- Навигация ---

    private fun push(screen: Screen) {
        navForward = true
        stack.add(screen)
    }

    fun back() {
        if (stack.size > 1) {
            navForward = false
            stack.removeAt(stack.lastIndex)
        }
    }

    fun openSearch() = push(Screen.Search)

    /** Порядок корневых вкладок нижней панели — нужен для направления анимации. */
    private val tabOrder = listOf(Screen.Home, Screen.Search, Screen.Library, Screen.Settings)

    /** Переключение корневой вкладки: стек сбрасывается до одного экрана. */
    fun openTab(screen: Screen) {
        if (stack.size == 1 && stack.first() == screen) return
        navForward = tabOrder.indexOf(screen) >= tabOrder.indexOf(stack.first())
        stack.clear()
        stack.add(screen)
    }

    /** Текущая корневая вкладка — основание стека. */
    val currentTab: Screen get() = stack.first()

    fun openAlbum(album: Album) {
        val screen = Screen.AlbumDetail(album)
        push(screen)
        loadDetail(screen) { it.albumSongs(album) }
    }

    fun openArtist(artist: Artist) {
        val screen = Screen.ArtistDetail(artist)
        push(screen)
        loadDetail(screen) { it.artistSongs(artist) }
    }

    private fun loadDetail(screen: Screen, load: suspend (MusicSource) -> List<Song>) {
        val src = source ?: return
        if (detailSongs.containsKey(screen)) return
        viewModelScope.launch {
            try {
                detailSongs[screen] = load(src)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                detailSongs[screen] = emptyList()
                notify(e.localizedMessage ?: "Ошибка загрузки")
            }
        }
    }

    // --- Поиск ---

    fun onQuery(q: String) {
        query = q
        searchJob?.cancel()
        if (q.isBlank()) {
            searchResult = null
            searching = false
            return
        }
        val src = source ?: return
        searchJob = viewModelScope.launch {
            delay(350)
            searching = true
            try {
                searchResult = src.search(q.trim())
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                notify(e.localizedMessage ?: "Ошибка поиска")
            } finally {
                searching = false
            }
        }
    }

    // --- Удаление треков с NAS ---

    /** Трек, для которого показан диалог подтверждения удаления. */
    /** Трек, для которого открыт выбор плейлиста. */
    var playlistPickerFor by mutableStateOf<Song?>(null)

    // --- Плейлисты ---

    fun createPlaylist(name: String) {
        viewModelScope.launch {
            prefs.createPlaylist(name)
            notify("Плейлист создан")
        }
    }

    fun renamePlaylist(id: String, name: String) {
        viewModelScope.launch { prefs.renamePlaylist(id, name) }
    }

    fun deletePlaylist(id: String) {
        viewModelScope.launch {
            prefs.deletePlaylist(id)
            notify("Плейлист удалён")
        }
    }

    fun addToPlaylist(id: String, song: Song) {
        viewModelScope.launch {
            prefs.addToPlaylist(id, song)
            notify("Добавлено в плейлист")
        }
    }

    fun removeFromPlaylist(id: String, songId: String) {
        viewModelScope.launch { prefs.removeFromPlaylist(id, songId) }
    }

    fun openPlaylist(id: String) = push(Screen.PlaylistDetail(id))
    fun openStats() = push(Screen.Stats)

    // --- Кроссфейд и эквалайзер ---

    fun setCrossfade(sec: Int) {
        viewModelScope.launch { prefs.setCrossfade(sec) }
    }

    fun setEq(enabled: Boolean, bands: List<Int>) {
        viewModelScope.launch { prefs.setEq(enabled, bands) }
    }

    /** Применяет настройки эквалайзера к текущей аудиосессии. Вызывается при изменении настроек и старте трека. */
    fun applyEqualizer() {
        val sid = com.sonora.player.player.PlaybackService.audioSessionId
        if (sid != 0) {
            com.sonora.player.player.EqManager.attach(sid)
            com.sonora.player.player.EqManager.apply(eqEnabled.value, eqBands.value)
        }
    }

    /** Песня удалена с NAS — убираем её и из плейлистов. */
    fun purgeSong(songId: String) {
        viewModelScope.launch { prefs.removeSongEverywhere(songId) }
    }

    // --- Обновления приложения ---

    var updateInfo by mutableStateOf<com.sonora.player.data.UpdateInfo?>(null)
    var updateProgress by mutableStateOf<Float?>(null)
    var updateError by mutableStateOf(false)
    var updateDismissed by mutableStateOf(false)
    private var updateChecked = false

    fun checkForUpdate(manual: Boolean = false) {
        if (updateChecked && !manual) return
        updateChecked = true
        viewModelScope.launch {
            val info = com.sonora.player.data.UpdateChecker.check(com.sonora.player.BuildConfig.VERSION_NAME)
            if (info != null) {
                updateInfo = info
                updateDismissed = false
            } else if (manual) {
                notify("У вас последняя версия")
            }
        }
    }

    fun dismissUpdate() {
        updateDismissed = true
    }

    fun startUpdate() {
        val info = updateInfo ?: return
        if (updateProgress != null) return
        viewModelScope.launch {
            updateError = false
            updateProgress = 0f
            val dir = java.io.File(getApplication<android.app.Application>().cacheDir, "apk")
            val file = com.sonora.player.data.UpdateChecker.download(info, dir) { p ->
                updateProgress = p
            }
            if (file == null) {
                updateProgress = null
                updateError = true
                return@launch
            }
            installApk(file)
        }
    }

    private fun installApk(file: java.io.File) {
        val app = getApplication<android.app.Application>()
        val uri = androidx.core.content.FileProvider.getUriForFile(app, app.packageName + ".fileprovider", file)
        val intent = android.content.Intent(android.content.Intent.ACTION_VIEW).apply {
            setDataAndType(uri, "application/vnd.android.package-archive")
            addFlags(android.content.Intent.FLAG_ACTIVITY_NEW_TASK)
            addFlags(android.content.Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        app.startActivity(intent)
    }

    var pendingDelete by mutableStateOf<Song?>(null)

    fun dismissDelete() {
        pendingDelete = null
    }

    fun confirmDelete() {
        val song = pendingDelete ?: return
        pendingDelete = null
        val src = source ?: return
        if (!src.canDelete) {
            notify("Источник не поддерживает удаление")
            return
        }
        viewModelScope.launch {
            try {
                src.delete(song)
                songs = songs.filter { it.id != song.id }
                searchResult = searchResult?.let { it.copy(songs = it.songs.filter { s -> s.id != song.id }) }
                prefs.removeFavorite(song.id)
                prefs.removeSongEverywhere(song.id)
                prefs.removeStat(song.id)
                // Убираем из очереди воспроизведения.
                val q = player.state.value.queue
                for (i in q.indices.reversed()) {
                    if (q[i].id == song.id) player.removeAt(i)
                }
                notify("«${song.title}» удалён с NAS")
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                notify(e.localizedMessage ?: "Не удалось удалить трек")
            }
        }
    }

    // --- Профиль ---

    fun setProfile(name: String, emoji: String) {
        viewModelScope.launch { prefs.setProfile(name, emoji) }
        notify("Профиль обновлён")
    }

    // --- Воспроизведение ---

    fun play(list: List<Song>, index: Int = 0, shuffle: Boolean = false) {
        val src = source ?: return
        player.play(list, index, src, shuffle)
    }

    fun shuffleAll() {
        if (songs.isEmpty()) return
        play(songs, shuffle = true)
        playerExpanded = true
    }

    fun onSongAction(song: Song, action: SongAction) {
        val src = source ?: return
        when (action) {
            SongAction.PlayNext -> {
                player.playNext(song, src)
                notify("«${song.title}» будет следующей")
            }
            SongAction.AddToQueue -> {
                player.addToQueue(song, src)
                notify("Добавлено в очередь")
            }
            SongAction.ToggleFavorite -> toggleFavorite(song)
            SongAction.GoToAlbum -> {
                playerExpanded = false
                openAlbum(Album(song.album, song.albumArtist.ifBlank { song.artist }, song.year))
            }
            SongAction.GoToArtist -> {
                playerExpanded = false
                openArtist(Artist(song.artist))
            }
            SongAction.AddToPlaylist -> playlistPickerFor = song
            SongAction.DeleteFromNas -> {
                if (source?.canDelete == true) pendingDelete = song
                else notify("Удаление недоступно для этого источника")
            }
        }
    }

    fun toggleFavorite(song: Song) {
        val wasFavorite = song.id in favoriteIds.value
        viewModelScope.launch { prefs.toggleFavorite(song) }
        notify(if (wasFavorite) "Убрано из избранного" else "Добавлено в избранное")
    }

    fun cover(song: Song) = source?.songCover(song)
    fun albumCover(album: Album) = source?.albumCover(album)
    fun artistCover(artist: Artist) = source?.artistCover(artist)

    // --- Настройки ---

    fun setDynamicColors(value: Boolean) {
        viewModelScope.launch { prefs.setDynamicColors(value) }
    }

    fun setThemeMode(mode: ThemeMode) {
        viewModelScope.launch { prefs.setThemeMode(mode) }
    }

    fun setTranscode(value: Boolean) {
        viewModelScope.launch { prefs.setTranscode(value) }
    }

    fun clearHistory() {
        viewModelScope.launch { prefs.clearStats() }
        notify("История очищена")
    }

    fun notify(message: String) {
        toast = message
        toastJob?.cancel()
        toastJob = viewModelScope.launch {
            delay(2200)
            toast = null
        }
    }

    private companion object {
        const val PAGE = 300
    }
}
