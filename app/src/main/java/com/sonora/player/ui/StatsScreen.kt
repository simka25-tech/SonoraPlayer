package com.sonora.player.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.rounded.Album
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.Person
import androidx.compose.material.icons.rounded.QueryBuilder
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.sonora.player.MainViewModel

/** Расширенная статистика прослушиваний: время, топы треков, исполнителей и альбомов. */
@Composable
fun StatsScreen(vm: MainViewModel, bottomPad: Dp) {
    val stats by vm.stats.collectAsStateWithLifecycle()

    val totalPlays = remember(stats) { stats.sumOf { it.count } }
    val totalMinutes = remember(stats) { stats.sumOf { it.count * it.song.durationMs } / 60_000 }
    val topTracks = remember(stats) { stats.sortedByDescending { it.count }.take(10) }
    val topArtists = remember(stats) {
        stats.groupBy { it.song.artist.ifBlank { "Неизвестный" } }
            .map { (a, list) -> a to list.sumOf { it.count } }
            .sortedByDescending { it.second }.take(5)
    }
    val topAlbums = remember(stats) {
        stats.groupBy { it.song.album.ifBlank { "Без альбома" } to it.song.artist }
            .map { (key, list) -> key.first to list.sumOf { it.count } }
            .sortedByDescending { it.second }.take(5)
    }
    val weekMs = remember(stats) {
        val weekAgo = System.currentTimeMillis() - 7L * 24 * 3600 * 1000
        stats.filter { it.lastPlayed >= weekAgo }.sumOf { it.count * it.song.durationMs } / 60_000
    }

    LazyColumn(
        Modifier.fillMaxSize(),
        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, bottom = bottomPad, top = 4.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        item {
            Row(verticalAlignment = Alignment.CenterVertically) {
                IconButton(onClick = vm::back) {
                    Icon(Icons.AutoMirrored.Rounded.ArrowBack, "Назад")
                }
                Text("Статистика", style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold)
            }
        }

        item {
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                StatCard("Всего за неделю", formatMinutes(weekMs), Modifier.weight(1f))
                StatCard("Всего прослушано", formatMinutes(totalMinutes), Modifier.weight(1f))
            }
        }
        item {
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                StatCard("Прослушиваний", "$totalPlays", Modifier.weight(1f))
                StatCard("Треков в истории", "${stats.size}", Modifier.weight(1f))
            }
        }

        if (topTracks.isNotEmpty()) {
            item { SectionHeader("Топ треков") }
            itemsIndexed(topTracks) { i, st ->
                LeaderRow(
                    num = i + 1,
                    title = st.song.title,
                    subtitle = st.song.artist,
                    count = st.count,
                    icon = { Icon(Icons.Rounded.MusicNote, null, tint = MaterialTheme.colorScheme.primary) },
                )
            }
        }
        if (topArtists.isNotEmpty()) {
            item { SectionHeader("Топ исполнителей") }
            itemsIndexed(topArtists) { i, (artist, count) ->
                LeaderRow(
                    num = i + 1,
                    title = artist,
                    subtitle = null,
                    count = count,
                    icon = { Icon(Icons.Rounded.Person, null, tint = MaterialTheme.colorScheme.primary) },
                )
            }
        }
        if (topAlbums.isNotEmpty()) {
            item { SectionHeader("Топ альбомов") }
            itemsIndexed(topAlbums) { i, (album, count) ->
                LeaderRow(
                    num = i + 1,
                    title = album,
                    subtitle = null,
                    count = count,
                    icon = { Icon(Icons.Rounded.Album, null, tint = MaterialTheme.colorScheme.primary) },
                )
            }
        }
        if (stats.isEmpty()) {
            item {
                Column(
                    Modifier
                        .fillMaxWidth()
                        .padding(48.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Icon(
                        Icons.Rounded.QueryBuilder, null,
                        Modifier.size(40.dp),
                        tint = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.5f),
                    )
                    Text(
                        "Слушайте музыку — здесь появится статистика",
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
        }
    }
}

@Composable
private fun StatCard(label: String, value: String, modifier: Modifier = Modifier) {
    Column(
        modifier
            .clip(RoundedCornerShape(18.dp))
            .background(Surface1)
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        Text(value, style = MaterialTheme.typography.headlineSmall, fontWeight = FontWeight.Bold, color = MaterialTheme.colorScheme.primary)
        Text(label, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}

@Composable
private fun LeaderRow(num: Int, title: String, subtitle: String?, count: Int, icon: @Composable () -> Unit) {
    Row(
        Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(Surface1)
            .padding(horizontal = 12.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Box(
            Modifier
                .size(28.dp)
                .clip(CircleShape)
                .background(MaterialTheme.colorScheme.primary.copy(alpha = 0.15f)),
            contentAlignment = Alignment.Center,
        ) {
            Text("$num", style = MaterialTheme.typography.labelMedium, fontWeight = FontWeight.Bold, color = MaterialTheme.colorScheme.primary)
        }
        icon()
        Column(Modifier.weight(1f)) {
            Text(title, maxLines = 1, overflow = TextOverflow.Ellipsis, fontWeight = FontWeight.Medium)
            if (subtitle != null) {
                Text(subtitle, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
        }
        Text(
            plural(count, "раз", "раза", "раз"),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}

private fun formatMinutes(min: Long): String = when {
    min < 1 -> "0 мин"
    min < 60 -> "$min мин"
    else -> "${min / 60} ч ${min % 60} мин"
}
