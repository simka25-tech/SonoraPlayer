package com.sonora.player.ui

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.shrinkVertically
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.DarkMode
import androidx.compose.material.icons.rounded.LibraryMusic
import androidx.compose.material.icons.rounded.LightMode
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Shuffle
import androidx.compose.material.icons.rounded.WifiOff
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.sonora.player.MainViewModel
import com.sonora.player.data.ThemeMode
import java.util.Calendar

fun greeting(): String = when (Calendar.getInstance().get(Calendar.HOUR_OF_DAY)) {
    in 5..11 -> "Доброе утро"
    in 12..17 -> "Добрый день"
    in 18..22 -> "Добрый вечер"
    else -> "Доброй ночи"
}

@Composable
fun HomeScreen(vm: MainViewModel, bottomPad: Dp) {
    Column(
        Modifier
            .fillMaxSize()
            .statusBarsPadding(),
    ) {
        Row(
            Modifier
                .fillMaxWidth()
                .padding(start = 20.dp, end = 8.dp, top = 12.dp, bottom = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(Modifier.weight(1f)) {
                Text(greeting(), style = MaterialTheme.typography.headlineMedium)
                Text(
                    vm.source?.title.orEmpty(),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
            ThemeToggle(vm)
        }
        AnimatedVisibility(vm.libraryError != null, enter = expandVertically() + fadeIn(), exit = shrinkVertically() + fadeOut()) {
            ErrorBanner(vm.libraryError.orEmpty(), vm::loadLibrary)
        }
        OverviewPage(vm, bottomPad)
    }
}


@Composable
fun ThemeToggle(vm: MainViewModel) {
    val dark = IsDark
    IconButton(onClick = { vm.setThemeMode(if (dark) ThemeMode.Light else ThemeMode.Dark) }) {
        AnimatedContent(
            dark,
            transitionSpec = {
                (fadeIn(tween(300, easing = Motion.Standard)) + scaleIn(tween(400, easing = Motion.Decelerate), initialScale = 0.5f) +
                    slideInVertically(tween(400, easing = Motion.Decelerate)) { it / 2 }) togetherWith
                    (fadeOut(tween(200)) + slideOutVertically(tween(250, easing = Motion.Accelerate)) { -it / 2 })
            },
            label = "themeIcon",
        ) { isDark ->
            Icon(if (isDark) Icons.Rounded.DarkMode else Icons.Rounded.LightMode, "Тема")
        }
    }
}

@Composable
fun ErrorBanner(message: String, onRetry: () -> Unit) {
    Row(
        Modifier
            .fillMaxWidth()
            .padding(horizontal = 16.dp, vertical = 4.dp)
            .clip(RoundedCornerShape(16.dp))
            .background(MaterialTheme.colorScheme.error.copy(alpha = 0.14f))
            .padding(start = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(Icons.Rounded.WifiOff, null, tint = MaterialTheme.colorScheme.error)
        Text(message, Modifier.weight(1f).padding(horizontal = 10.dp), style = MaterialTheme.typography.bodySmall)
        TextButton(onClick = onRetry) {
            Icon(Icons.Rounded.Refresh, null, Modifier.size(18.dp))
            Spacer(Modifier.width(4.dp))
            Text("Повторить")
        }
    }
}

@Composable
fun OverviewPage(vm: MainViewModel, bottomPad: Dp) {
    val stats by vm.stats.collectAsStateWithLifecycle()
    val favorites by vm.favorites.collectAsStateWithLifecycle()
    val p by vm.player.state.collectAsStateWithLifecycle()
    val recent = remember(stats) { stats.sortedByDescending { it.lastPlayed }.take(15).map { it.song } }
    val top = remember(stats) { stats.filter { it.count > 1 }.sortedByDescending { it.count }.take(5) }
    val picks = remember(vm.albums) { vm.albums.shuffled().take(12) }
    val favIds by vm.favoriteIds.collectAsStateWithLifecycle()

    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(bottom = bottomPad)) {
        item { LuckyCard(enabled = vm.songs.isNotEmpty(), onClick = vm::shuffleAll) }

        if (vm.libraryLoading && vm.songs.isEmpty()) {
            item { ShimmerList(rows = 4) }
        }

        if (recent.isNotEmpty()) {
            item { SectionHeader("Недавно прослушанные") }
            item {
                LazyRow(contentPadding = PaddingValues(horizontal = 20.dp), horizontalArrangement = Arrangement.spacedBy(14.dp)) {
                    itemsIndexed(recent, key = { _, s -> s.id }) { i, s ->
                        SongCard(s, vm.cover(s), p.current?.id == s.id, p.isPlaying) { vm.play(recent, i) }
                    }
                }
            }
        }

        if (top.isNotEmpty()) {
            item { SectionHeader("Чаще всего") }
            itemsIndexed(top, key = { _, st -> "top-" + st.song.id }) { i, st ->
                SongRow(
                    song = st.song,
                    cover = vm.cover(st.song),
                    isCurrent = p.current?.id == st.song.id,
                    isPlaying = p.isPlaying,
                    isFavorite = st.song.id in favIds,
                    onClick = { vm.play(top.map { it.song }, i) },
                    onAction = { vm.onSongAction(st.song, it) },
                    subtitle = "${st.song.artist} · ${plural(st.count, "прослушивание", "прослушивания", "прослушиваний")}",
                    leading = {
                        Text(
                            "${i + 1}",
                            Modifier.width(30.dp),
                            style = MaterialTheme.typography.titleLarge,
                            color = MaterialTheme.colorScheme.primary,
                            textAlign = TextAlign.Center,
                        )
                    },
                )
            }
        }

        if (picks.isNotEmpty()) {
            item { SectionHeader("Альбомы для вас") }
            item {
                LazyRow(contentPadding = PaddingValues(horizontal = 20.dp), horizontalArrangement = Arrangement.spacedBy(14.dp)) {
                    items(picks) { album ->
                        AlbumCard(album, vm.albumCover(album), Modifier.width(150.dp)) { vm.openAlbum(album) }
                    }
                }
            }
        }

        if (favorites.isNotEmpty()) {
            item { SectionHeader("Избранное") }
            item {
                LazyRow(contentPadding = PaddingValues(horizontal = 20.dp), horizontalArrangement = Arrangement.spacedBy(14.dp)) {
                    itemsIndexed(favorites.take(20), key = { _, s -> "fav-" + s.id }) { i, s ->
                        SongCard(s, vm.cover(s), p.current?.id == s.id, p.isPlaying) { vm.play(favorites, i) }
                    }
                }
            }
        }

        if (!vm.libraryLoading && recent.isEmpty() && vm.songs.isEmpty()) {
            item {
                EmptyState(Icons.Rounded.LibraryMusic, "Библиотека пуста", "Добавьте музыку в Audio Station на вашем NAS")
            }
        } else if (recent.isEmpty() && !vm.libraryLoading) {
            item {
                EmptyState(Icons.Rounded.LibraryMusic, "Здесь появится история", "Включите любой трек — Sonora запомнит, что вы слушаете")
            }
        }
    }
}

/** Карточка «Мне повезёт» с переливающимся градиентом. */
@Composable
fun LuckyCard(enabled: Boolean, onClick: () -> Unit) {
    val transition = rememberInfiniteTransition(label = "lucky")
    val shift by transition.animateFloat(0f, 1f, infiniteRepeatable(tween(4500), RepeatMode.Reverse), label = "luckyShift")
    val accent = MaterialTheme.colorScheme.primary
    Box(
        Modifier
            .padding(horizontal = 16.dp, vertical = 8.dp)
            .fillMaxWidth()
            .height(128.dp)
            .bouncyClick(onClick = { if (enabled) onClick() })
            .clip(RoundedCornerShape(26.dp))
            .drawBehind {
                drawRect(
                    Brush.linearGradient(
                        listOf(accent, Violet, Teal),
                        start = Offset(size.width * shift - size.width, 0f),
                        end = Offset(size.width * shift + size.width, size.height),
                    ),
                )
            }
            .padding(22.dp),
    ) {
        Column(Modifier.align(Alignment.CenterStart)) {
            Text("Мне повезёт", style = MaterialTheme.typography.headlineSmall, color = Color.White)
            Spacer(Modifier.height(4.dp))
            Text(
                "Случайный микс из вашей библиотеки",
                style = MaterialTheme.typography.bodyMedium,
                color = Color.White.copy(alpha = 0.85f),
            )
        }
        Icon(
            Icons.Rounded.Shuffle, null,
            tint = Color.White.copy(alpha = 0.9f),
            modifier = Modifier
                .align(Alignment.CenterEnd)
                .size(52.dp)
                .graphicsLayer { rotationZ = (shift - 0.5f) * 20f },
        )
    }
}
