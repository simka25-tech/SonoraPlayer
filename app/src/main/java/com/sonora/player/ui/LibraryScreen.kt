@file:OptIn(ExperimentalFoundationApi::class)

package com.sonora.player.ui

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.PagerState
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.FavoriteBorder
import androidx.compose.material.icons.rounded.LibraryMusic
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.sonora.player.MainViewModel
import kotlinx.coroutines.launch
import kotlin.math.abs

private val libraryTabs = listOf("Треки", "Альбомы", "Исполнители", "Избранное", "Плейлисты")

@Composable
fun LibraryScreen(vm: MainViewModel, bottomPad: Dp) {
    val pager = rememberPagerState { libraryTabs.size }
    val scope = rememberCoroutineScope()

    Column(
        Modifier
            .fillMaxSize()
            .statusBarsPadding(),
    ) {
        Text(
            "Моя медиатека",
            style = MaterialTheme.typography.headlineMedium,
            modifier = Modifier.padding(start = 20.dp, top = 16.dp, bottom = 2.dp),
        )
        PillTabs(libraryTabs, pager) {
            scope.launch { pager.animateScrollToPage(it, animationSpec = tween(450, easing = Motion.Emphasized)) }
        }
        AnimatedVisibility(vm.libraryError != null, enter = expandVertically() + fadeIn(), exit = shrinkVertically() + fadeOut()) {
            ErrorBanner(vm.libraryError.orEmpty(), vm::loadLibrary)
        }
        HorizontalPager(pager, Modifier.weight(1f)) { page ->
            when (page) {
                0 -> SongsPage(vm, bottomPad)
                1 -> AlbumsPage(vm, bottomPad)
                2 -> ArtistsPage(vm, bottomPad)
                3 -> FavoritesPage(vm, bottomPad)
                else -> PlaylistsPage(vm, bottomPad)
            }
        }
    }
}


/** Вкладки, цвет которых непрерывно следует за положением пейджера при свайпе. */
@Composable
fun PillTabs(titles: List<String>, pager: PagerState, onSelect: (Int) -> Unit) {
    val listState = rememberLazyListState()
    LaunchedEffect(pager.targetPage) {
        listState.animateScrollToItem((pager.targetPage - 1).coerceAtLeast(0))
    }
    val accent = MaterialTheme.colorScheme.primary
    val onAccent = MaterialTheme.colorScheme.onPrimary
    val idle = MaterialTheme.colorScheme.surfaceVariant
    val onIdle = MaterialTheme.colorScheme.onSurfaceVariant
    LazyRow(
        state = listState,
        contentPadding = PaddingValues(horizontal = 16.dp, vertical = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        itemsIndexed(titles) { i, title ->
            val fraction by remember(pager, i) {
                derivedStateOf {
                    (1f - abs(pager.currentPage + pager.currentPageOffsetFraction - i)).coerceIn(0f, 1f)
                }
            }
            Box(
                Modifier
                    .clip(CircleShape)
                    .drawBehind { drawRect(lerp(idle, accent, fraction)) }
                    .clickable { onSelect(i) }
                    .padding(horizontal = 18.dp, vertical = 9.dp),
            ) {
                Text(
                    title,
                    color = lerp(onIdle, onAccent, fraction),
                    style = MaterialTheme.typography.labelLarge,
                    fontWeight = FontWeight.SemiBold,
                )
            }
        }
    }
}

@Composable
fun SongsPage(vm: MainViewModel, bottomPad: Dp) {
    val p by vm.player.state.collectAsStateWithLifecycle()
    val favIds by vm.favoriteIds.collectAsStateWithLifecycle()
    val state = rememberLazyListState()
    val songs = vm.songs
    val nearEnd by remember {
        derivedStateOf {
            val last = state.layoutInfo.visibleItemsInfo.lastOrNull()?.index ?: 0
            last >= state.layoutInfo.totalItemsCount - 15
        }
    }
    LaunchedEffect(nearEnd, songs.size) { if (nearEnd) vm.loadMoreSongs() }

    if (songs.isEmpty()) {
        if (vm.libraryLoading) ShimmerList() else EmptyState(Icons.Rounded.LibraryMusic, "Нет песен", "В библиотеке пока ничего нет")
        return
    }
    LazyColumn(Modifier.fillMaxSize(), state = state, contentPadding = PaddingValues(bottom = bottomPad)) {
        item {
            PlayShuffleHeader(
                plural(vm.songsTotal, "трек", "трека", "треков"),
                onPlay = { vm.play(songs, 0) },
                onShuffle = { vm.play(songs, shuffle = true) },
            )
        }
        itemsIndexed(songs, key = { _, s -> s.id }) { i, s ->
            SongRow(
                song = s,
                cover = vm.cover(s),
                isCurrent = p.current?.id == s.id,
                isPlaying = p.isPlaying,
                isFavorite = s.id in favIds,
                onClick = { vm.play(songs, i) },
                onAction = { vm.onSongAction(s, it) },
                modifier = Modifier.animateItem(),
            )
        }
        if (vm.songsLoading) {
            item {
                Box(
                    Modifier
                        .fillMaxWidth()
                        .padding(16.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    CircularProgressIndicator(Modifier.size(24.dp), strokeWidth = 2.dp)
                }
            }
        }
    }
}

@Composable
fun AlbumsPage(vm: MainViewModel, bottomPad: Dp) {
    if (vm.albums.isEmpty()) {
        if (vm.libraryLoading) ShimmerList() else EmptyState(Icons.Rounded.LibraryMusic, "Нет альбомов", "Альбомы появятся, когда в библиотеке будет музыка")
        return
    }
    LazyVerticalGrid(
        columns = GridCells.Adaptive(150.dp),
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 8.dp, bottom = bottomPad),
        horizontalArrangement = Arrangement.spacedBy(14.dp),
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {
        items(vm.albums) { album ->
            AlbumCard(album, vm.albumCover(album)) { vm.openAlbum(album) }
        }
    }
}

@Composable
fun ArtistsPage(vm: MainViewModel, bottomPad: Dp) {
    if (vm.artists.isEmpty()) {
        if (vm.libraryLoading) ShimmerList() else EmptyState(Icons.Rounded.LibraryMusic, "Нет исполнителей", "Исполнители появятся вместе с музыкой")
        return
    }
    LazyVerticalGrid(
        columns = GridCells.Adaptive(110.dp),
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 8.dp, bottom = bottomPad),
        horizontalArrangement = Arrangement.spacedBy(14.dp),
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {
        items(vm.artists) { artist ->
            ArtistItem(artist, vm.artistCover(artist)) { vm.openArtist(artist) }
        }
    }
}

@Composable
fun FavoritesPage(vm: MainViewModel, bottomPad: Dp) {
    val favorites by vm.favorites.collectAsStateWithLifecycle()
    val p by vm.player.state.collectAsStateWithLifecycle()
    if (favorites.isEmpty()) {
        EmptyState(
            Icons.Rounded.FavoriteBorder,
            "Пока нет избранного",
            "Нажмите на сердечко в плеере или в меню песни, чтобы сохранить её здесь",
        )
        return
    }
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(bottom = bottomPad)) {
        item {
            PlayShuffleHeader(
                plural(favorites.size, "трек", "трека", "треков"),
                onPlay = { vm.play(favorites, 0) },
                onShuffle = { vm.play(favorites, shuffle = true) },
            )
        }
        itemsIndexed(favorites, key = { _, s -> s.id }) { i, s ->
            SongRow(
                song = s,
                cover = vm.cover(s),
                isCurrent = p.current?.id == s.id,
                isPlaying = p.isPlaying,
                isFavorite = true,
                onClick = { vm.play(favorites, i) },
                onAction = { vm.onSongAction(s, it) },
                modifier = Modifier.animateItem(),
            )
        }
    }
}
