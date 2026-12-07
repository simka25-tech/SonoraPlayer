package com.sonora.player.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Album
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.Person
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.QueueMusic
import androidx.compose.material.icons.rounded.Shuffle
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.sonora.player.AppState
import com.sonora.player.data.Playlist
import com.sonora.player.data.Song

/** Раздел «Плейлисты»: список, детали выбранного, создание и редактирование. */
@Composable
fun PlaylistsScreen(app: AppState) {
    val data by app.store.data.collectAsState()
    val playlists = data.playlists
    val openId = app.openPlaylistId
    val open = playlists.firstOrNull { it.id == openId }
    var creating by remember { mutableStateOf(false) }
    var renaming by remember { mutableStateOf<Playlist?>(null) }

    Column(Modifier.fillMaxSize().padding(PagePadding)) {
        if (open == null) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text("Плейлисты", style = MaterialTheme.typography.headlineMedium, modifier = Modifier.weight(1f))
                PillButton("Новый плейлист", Icons.Rounded.Add, primary = true) { creating = true }
            }
            LazyColumn(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.padding(top = 16.dp)) {
                if (playlists.isEmpty()) {
                    item {
                        Text(
                            "Плейлистов пока нет — создайте первый и добавляйте треки через меню у любой песни",
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.padding(vertical = 24.dp),
                        )
                    }
                }
                items(playlists, key = { it.id }) { pl ->
                    glassCard(Modifier.fillMaxWidth()) {
                        Row(
                            Modifier.fillMaxWidth().padding(14.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(12.dp),
                        ) {
                            Icon(Icons.Rounded.QueueMusic, null, tint = MaterialTheme.colorScheme.primary)
                            Column(Modifier.weight(1f)) {
                                Text(pl.name, fontWeight = FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                Text(
                                    plural(pl.songs.size, "трек", "трека", "треков"),
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                            if (pl.songs.isNotEmpty()) {
                                PillButton("Слушать", Icons.Rounded.PlayArrow, primary = true) { app.play(pl.songs, 0) }
                                PillButton("Перемешать", Icons.Rounded.Shuffle, primary = false) { app.play(pl.songs, shuffle = true) }
                            }
                            PillButton("Открыть", Icons.Rounded.Edit, primary = false) { app.openPlaylistId = pl.id }
                            IconButton(onClick = { app.deletePlaylist(pl.id) }) {
                                Icon(Icons.Rounded.DeleteOutline, "Удалить", tint = MaterialTheme.colorScheme.error)
                            }
                        }
                    }
                }
            }
        } else {
            Row(verticalAlignment = Alignment.CenterVertically) {
                TextButton(onClick = { app.openPlaylistId = null }) { Text("← Назад") }
                Text(open.name, style = MaterialTheme.typography.headlineMedium, modifier = Modifier.weight(1f), maxLines = 1, overflow = TextOverflow.Ellipsis)
                PillButton("Переименовать", Icons.Rounded.Edit, primary = false) { renaming = open }
                if (open.songs.isNotEmpty()) {
                    PillButton("Слушать", Icons.Rounded.PlayArrow, primary = true) { app.play(open.songs, 0) }
                }
            }
            LazyColumn(verticalArrangement = Arrangement.spacedBy(4.dp), modifier = Modifier.padding(top = 12.dp)) {
                items(open.songs, key = { it.id }) { song ->
                    val state by app.player.state.collectAsState()
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        SongRow(
                            song = song,
                            cover = app.cover(song),
                            isCurrent = state.current?.id == song.id,
                            isPlaying = state.isPlaying,
                            isFavorite = song.id in app.favoriteIds,
                            onClick = { app.play(open.songs, open.songs.indexOf(song)) },
                            onAction = { app.onSongAction(song, it) },
                            modifier = Modifier.weight(1f),
                        )
                        IconButton(onClick = { app.removeFromPlaylist(open.id, song.id) }) {
                            Icon(Icons.Rounded.DeleteOutline, "Убрать из плейлиста", tint = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                    }
                }
                if (open.songs.isEmpty()) {
                    item {
                        Text(
                            "Пока пусто. Добавляйте треки через меню у любой песни",
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.padding(vertical = 24.dp),
                        )
                    }
                }
            }
        }
    }

    if (creating) {
        PlaylistNameDialog("Новый плейлист", "", onDismiss = { creating = false }) { name ->
            app.createPlaylist(name)
            creating = false
        }
    }
    renaming?.let { pl ->
        PlaylistNameDialog("Переименовать", pl.name, onDismiss = { renaming = null }) { name ->
            app.renamePlaylist(pl.id, name)
            renaming = null
        }
    }
}

/** Статистика прослушиваний: время, топы. */
@Composable
fun StatsScreen(app: AppState) {
    val stats = app.stats
    val totalPlays = stats.sumOf { it.count }
    val totalMinutes = stats.sumOf { it.count * it.song.durationMs } / 60_000
    val weekAgo = System.currentTimeMillis() - 7L * 24 * 3600 * 1000
    val weekMinutes = stats.filter { it.lastPlayed >= weekAgo }.sumOf { it.count * it.song.durationMs } / 60_000
    val topTracks = stats.sortedByDescending { it.count }.take(10)
    val topArtists = stats.groupBy { it.song.artist.ifBlank { "Неизвестный" } }
        .map { (a, l) -> a to l.sumOf { it.count } }.sortedByDescending { it.second }.take(5)
    val topAlbums = stats.groupBy { it.song.album.ifBlank { "Без альбома" } }
        .map { (a, l) -> a to l.sumOf { it.count } }.sortedByDescending { it.second }.take(5)

    LazyColumn(Modifier.fillMaxSize().padding(PagePadding), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        item { Text("Статистика", style = MaterialTheme.typography.headlineMedium) }
        item {
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                StatCard("За неделю", formatMin(weekMinutes), Modifier.weight(1f))
                StatCard("Всего прослушано", formatMin(totalMinutes), Modifier.weight(1f))
                StatCard("Прослушиваний", "$totalPlays", Modifier.weight(1f))
                StatCard("Треков в истории", "${stats.size}", Modifier.weight(1f))
            }
        }
        if (topTracks.isNotEmpty()) {
            item { SectionHeader("Топ треков") }
            itemsIndexed(topTracks) { i, st ->
                LeaderRow(i + 1, st.song.title, st.song.artist, st.count) {
                    Icon(Icons.Rounded.MusicNote, null, tint = MaterialTheme.colorScheme.primary)
                }
            }
        }
        if (topArtists.isNotEmpty()) {
            item { SectionHeader("Топ исполнителей") }
            itemsIndexed(topArtists) { i, a ->
                LeaderRow(i + 1, a.first, null, a.second) {
                    Icon(Icons.Rounded.Person, null, tint = MaterialTheme.colorScheme.primary)
                }
            }
        }
        if (topAlbums.isNotEmpty()) {
            item { SectionHeader("Топ альбомов") }
            itemsIndexed(topAlbums) { i, a ->
                LeaderRow(i + 1, a.first, null, a.second) {
                    Icon(Icons.Rounded.Album, null, tint = MaterialTheme.colorScheme.primary)
                }
            }
        }
        if (stats.isEmpty()) {
            item {
                Text(
                    "Слушайте музыку — здесь появится статистика",
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.padding(vertical = 24.dp),
                )
            }
        }
    }
}

@Composable
private fun StatCard(label: String, value: String, modifier: Modifier = Modifier) {
    glassCard(modifier) {
        Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text(value, style = MaterialTheme.typography.headlineSmall, fontWeight = FontWeight.Bold, color = MaterialTheme.colorScheme.primary)
            Text(label, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
}

@Composable
private fun LeaderRow(num: Int, title: String, subtitle: String?, count: Int, icon: @Composable () -> Unit) {
    glassCard(Modifier.fillMaxWidth()) {
        Row(
            Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text("$num", fontWeight = FontWeight.Bold, color = MaterialTheme.colorScheme.primary)
            icon()
            Column(Modifier.weight(1f)) {
                Text(title, maxLines = 1, overflow = TextOverflow.Ellipsis, fontWeight = FontWeight.Medium)
                if (subtitle != null) {
                    Text(subtitle, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
            }
            Text(plural(count, "раз", "раза", "раз"), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
}

private fun formatMin(min: Long): String = when {
    min < 1 -> "0 мин"
    min < 60 -> "$min мин"
    else -> "${min / 60} ч ${min % 60} мин"
}

@Composable
private fun PlaylistNameDialog(title: String, initial: String, onDismiss: () -> Unit, onSave: (String) -> Unit) {
    var name by remember { mutableStateOf(initial) }
    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = Surface2,
        shape = RoundedCornerShape(24.dp),
        title = { Text(title) },
        text = {
            OutlinedTextField(
                value = name,
                onValueChange = { name = it.take(60) },
                label = { Text("Название") },
                singleLine = true,
                shape = RoundedCornerShape(14.dp),
            )
        },
        confirmButton = {
            TextButton(onClick = { if (name.isNotBlank()) onSave(name) }, enabled = name.isNotBlank()) { Text("Сохранить") }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text("Отмена") }
        },
    )
}

/** Диалог выбора плейлиста для добавления трека. */
@Composable
fun AddToPlaylistDialog(app: AppState, song: Song, onDismiss: () -> Unit) {
    val data by app.store.data.collectAsState()
    var creating by remember { mutableStateOf(false) }
    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = Surface2,
        shape = RoundedCornerShape(24.dp),
        title = { Text("В плейлист") },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                DropdownMenuItem(
                    text = { Text("Новый плейлист", color = MaterialTheme.colorScheme.primary) },
                    leadingIcon = { Icon(Icons.Rounded.Add, null, tint = MaterialTheme.colorScheme.primary) },
                    onClick = { creating = true },
                )
                data.playlists.forEach { pl ->
                    DropdownMenuItem(
                        text = { Text("${pl.name} — ${pl.songs.size}") },
                        leadingIcon = { Icon(Icons.Rounded.QueueMusic, null) },
                        onClick = {
                            app.addToPlaylist(pl.id, song)
                            onDismiss()
                        },
                    )
                }
            }
        },
        confirmButton = {},
        dismissButton = {
            TextButton(onClick = onDismiss) { Text("Отмена") }
        },
    )
    if (creating) {
        PlaylistNameDialog("Новый плейлист", "", onDismiss = { creating = false }) { name ->
            app.createPlaylist(name)
            creating = false
        }
    }
}

/** Стеклянная карточка в стиле приложения. */
@Composable
private fun glassCard(modifier: Modifier = Modifier, content: @Composable () -> Unit) {
    Box(modifier.glass(RoundedCornerShape(16.dp))) { content() }
}
