package com.sonora.player.ui

import android.graphics.Color as AndroidColor
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.BackHandler
import androidx.activity.enableEdgeToEdge
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Home
import androidx.compose.material.icons.rounded.LibraryMusic
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.TextButton
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.sonora.player.AuthState
import com.sonora.player.MainViewModel
import com.sonora.player.Screen
import com.sonora.player.data.ThemeMode
import dev.chrisbanes.haze.HazeState
import dev.chrisbanes.haze.HazeStyle
import dev.chrisbanes.haze.HazeTint
import dev.chrisbanes.haze.hazeEffect
import dev.chrisbanes.haze.hazeSource
import dev.chrisbanes.haze.rememberHazeState
import com.sonora.player.player.PlayerUiState
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material.icons.rounded.SystemUpdateAlt

/** Высота контентной части нижней панели (без учёта системных инсетов). */
val NavBarHeight = 64.dp

@Composable
fun SonoraRoot(vm: MainViewModel) {
    val p by vm.player.state.collectAsStateWithLifecycle()
    val settings by vm.settings.collectAsStateWithLifecycle()
    val dark = when (settings.themeMode) {
        ThemeMode.Dark -> true
        ThemeMode.Light -> false
        ThemeMode.System -> isSystemInDarkTheme()
    }
    val cover = if (settings.dynamicColors && vm.auth == AuthState.LoggedIn) p.current?.let(vm::cover) else null
    val accent by rememberArtworkAccent(cover, dark)

    // Иконки статус-бара и навигации под цвет темы.
    val activity = LocalContext.current as? ComponentActivity
    LaunchedEffect(dark) {
        val transparent = AndroidColor.TRANSPARENT
        activity?.enableEdgeToEdge(
            statusBarStyle = if (dark) SystemBarStyle.dark(transparent) else SystemBarStyle.light(transparent, transparent),
            navigationBarStyle = if (dark) SystemBarStyle.dark(transparent) else SystemBarStyle.light(transparent, transparent),
        )
    }

    SonoraTheme(dark, accent) {
        CompositionLocalProvider(LocalCanDeleteFromNas provides (vm.source?.canDelete == true)) {
        Box(
            Modifier
                .fillMaxSize()
                .background(Bg),
        ) {
            AnimatedContent(
                vm.auth,
                transitionSpec = {
                    (fadeIn(tween(600, 100, Motion.Standard)) + scaleIn(tween(700, easing = Motion.Decelerate), initialScale = 0.96f)) togetherWith
                        fadeOut(tween(250, easing = Motion.Accelerate))
                },
                label = "auth",
            ) { auth ->
                when (auth) {
                    AuthState.Checking -> SplashScreen()
                    AuthState.LoggedOut -> LoginScreen(vm)
                    AuthState.LoggedIn -> MainScreen(vm, p)
                }
            }
            Toast(vm.toast, Modifier.align(Alignment.BottomCenter).padding(bottom = NavBarHeight + (if (p.current != null) 92.dp else 14.dp)))

            // Выбор плейлиста для трека.
            vm.playlistPickerFor?.let { song ->
                AddToPlaylistDialog(vm, song) { vm.playlistPickerFor = null }
            }

            // Уведомление о новой версии с красивой загрузкой.
            vm.updateInfo?.takeIf { !vm.updateDismissed }?.let { info ->
                val progress = vm.updateProgress
                AlertDialog(
                    onDismissRequest = { if (progress == null) vm.dismissUpdate() },
                    containerColor = Surface1,
                    shape = RoundedCornerShape(24.dp),
                    icon = { Icon(Icons.Rounded.SystemUpdateAlt, null, tint = MaterialTheme.colorScheme.primary) },
                    title = { Text("Обновление ${info.version}") },
                    text = {
                        Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                            Text("Доступна новая версия Sonora")
                            if (info.notes.isNotBlank()) {
                                Text(
                                    info.notes.take(400),
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                            if (progress != null) {
                                Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                                    LinearProgressIndicator(
                                        progress = { progress },
                                        modifier = Modifier.fillMaxWidth().clip(RoundedCornerShape(4.dp)),
                                    )
                                    Text(
                                        if (vm.updateError) "Ошибка загрузки — попробуйте позже" else "${(progress * 100).toInt()}%",
                                        style = MaterialTheme.typography.labelMedium,
                                        color = if (vm.updateError) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurfaceVariant,
                                    )
                                }
                            }
                        }
                    },
                    confirmButton = {
                        if (progress == null) {
                            TextButton(onClick = vm::startUpdate) { Text("Обновить") }
                        }
                    },
                    dismissButton = {
                        if (progress == null) {
                            TextButton(onClick = vm::dismissUpdate) { Text("Позже") }
                        }
                    },
                )
            }

            // Подтверждение удаления файла с NAS — действие необратимо.
            vm.pendingDelete?.let { song ->
                AlertDialog(
                    onDismissRequest = vm::dismissDelete,
                    containerColor = Surface1,
                    shape = RoundedCornerShape(24.dp),
                    icon = { Icon(Icons.Rounded.DeleteOutline, null, tint = MaterialTheme.colorScheme.error) },
                    title = { Text("Удалить с NAS?") },
                    text = {
                        Text("«${song.title}» — файл будет удалён с сервера безвозвратно, вместе с ним пропадёт сама песня из библиотеки.")
                    },
                    confirmButton = {
                        TextButton(onClick = vm::confirmDelete) {
                            Text("Удалить", color = MaterialTheme.colorScheme.error)
                        }
                    },
                    dismissButton = {
                        TextButton(onClick = vm::dismissDelete) { Text("Отмена") }
                    },
                )
            }
        }
        }
    }
}

@Composable
private fun MainScreen(vm: MainViewModel, p: PlayerUiState) {
    val hasPlayer = p.current != null
    val navBottom = WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding()
    val bottomPad = NavBarHeight + navBottom + (if (hasPlayer) 86.dp else 10.dp)
    val holder = rememberSaveableStateHolder()
    val hazeState = rememberHazeState()

    BackHandler(enabled = vm.playerExpanded || vm.stack.size > 1) {
        if (vm.playerExpanded) vm.playerExpanded = false else vm.back()
    }

    Box(Modifier.fillMaxSize()) {
        AnimatedContent(
            vm.stack.last(),
            modifier = Modifier.hazeSource(hazeState),
            transitionSpec = {
                val forward = vm.navForward
                // Новый экран мягко выезжает и проявляется, старый слегка уходит в сторону и гаснет.
                (slideInHorizontally(tween(500, easing = Motion.Emphasized)) { if (forward) it / 5 else -it / 5 } +
                    fadeIn(tween(350, 100, Motion.Standard))) togetherWith
                    (slideOutHorizontally(tween(450, easing = Motion.Emphasized)) { if (forward) -it / 8 else it / 8 } +
                        fadeOut(tween(200, easing = Motion.Accelerate)))
            },
            label = "nav",
        ) { screen ->
            holder.SaveableStateProvider(screen.toString()) {
                when (screen) {
                    Screen.Home -> HomeScreen(vm, bottomPad)
                    Screen.Search -> SearchScreen(vm, bottomPad)
                    Screen.Library -> LibraryScreen(vm, bottomPad)
                    Screen.Settings -> SettingsScreen(vm, bottomPad)
                    is Screen.AlbumDetail -> AlbumScreen(vm, screen.album, bottomPad)
                    is Screen.ArtistDetail -> ArtistScreen(vm, screen.artist, bottomPad)
            is Screen.PlaylistDetail -> PlaylistScreen(vm, screen.playlistId, bottomPad)
            Screen.Stats -> StatsScreen(vm, bottomPad)
                }
            }
        }

        // Нижняя область: мини-плеер над панелью навигации.
        Column(Modifier.align(Alignment.BottomCenter)) {
            AnimatedVisibility(
                visible = hasPlayer && !vm.playerExpanded,
                enter = slideInVertically(tween(500, easing = Motion.Emphasized)) { it } + fadeIn(tween(300)),
                exit = slideOutVertically(tween(300, easing = Motion.Accelerate)) { it } + fadeOut(tween(200)),
            ) {
                MiniPlayer(vm, p) { vm.playerExpanded = true }
            }
            BottomNavBar(current = vm.currentTab, hazeState = hazeState, onSelect = vm::openTab)
        }

        AnimatedVisibility(
            visible = hasPlayer && vm.playerExpanded,
            enter = slideInVertically(tween(550, easing = Motion.Emphasized)) { it } + fadeIn(tween(250)),
            exit = slideOutVertically(tween(380, easing = Motion.Emphasized)) { it } + fadeOut(tween(300, 80)),
        ) {
            PlayerScreen(vm) { vm.playerExpanded = false }
        }
    }
}

/** Нижняя панель навигации: Главная, Поиск, Моя медиатека, Параметры. */
@Composable
fun BottomNavBar(current: Screen, hazeState: HazeState, onSelect: (Screen) -> Unit) {
    val items = listOf(
        Triple(Screen.Home, "Главная", Icons.Rounded.Home),
        Triple(Screen.Search, "Поиск", Icons.Rounded.Search),
        Triple(Screen.Library, "Моя медиатека", Icons.Rounded.LibraryMusic),
        Triple(Screen.Settings, "Параметры", Icons.Rounded.Settings),
    )
    val outline = LocalSonoraColors.current.outline
    // «Матовое стекло»: контент за панелью размывается, сверху лёгкий тонирующий слой.
    val hazeStyle = HazeStyle(
        tint = HazeTint(Surface1.copy(alpha = 0.45f)),
        blurRadius = 42.dp,
        noiseFactor = 0.05f,
    )
    Row(
        Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(topStart = 24.dp, topEnd = 24.dp))
            .hazeEffect(hazeState, hazeStyle)
            .drawBehind {
                drawLine(outline.copy(alpha = 0.4f), start = Offset.Zero, end = Offset(size.width, 0f), strokeWidth = 0.5.dp.toPx())
            }
            .navigationBarsPadding()
            .height(NavBarHeight)
            .padding(horizontal = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        items.forEach { (screen, label, icon) ->
            NavItem(
                label = label,
                icon = icon,
                selected = current == screen,
                onClick = { onSelect(screen) },
                modifier = Modifier.weight(1f),
            )
        }
    }
}

@Composable
private fun NavItem(label: String, icon: ImageVector, selected: Boolean, onClick: () -> Unit, modifier: Modifier = Modifier) {
    val accent = MaterialTheme.colorScheme.primary
    val content by animateColorAsState(
        if (selected) accent else MaterialTheme.colorScheme.onSurfaceVariant,
        tween(300, easing = Motion.Standard),
        label = "navContent",
    )
    val indicator by animateColorAsState(
        if (selected) accent.copy(alpha = 0.16f) else accent.copy(alpha = 0f),
        tween(350, easing = Motion.Standard),
        label = "navIndicator",
    )
    val bounce by animateFloatAsState(
        if (selected) 1f else 0f,
        spring(dampingRatio = 0.55f, stiffness = 500f),
        label = "navBounce",
    )
    Column(
        modifier
            .clip(RoundedCornerShape(14.dp))
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = onClick,
            )
            .padding(vertical = 5.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        Box(
            Modifier
                .height(30.dp)
                .fillMaxWidth(0.62f)
                .clip(CircleShape)
                .background(indicator),
            contentAlignment = Alignment.Center,
        ) {
            Icon(
                icon,
                label,
                tint = content,
                modifier = Modifier
                    .size(23.dp)
                    .graphicsLayer {
                        // При выборе вкладки иконка мягко «подпрыгивает».
                        val s = 1f + bounce * 0.12f
                        scaleX = s
                        scaleY = s
                        translationY = -bounce * 1.5.dp.roundToPx()
                    },
            )
        }
        Text(
            label,
            color = content,
            fontSize = 10.5.sp,
            fontWeight = FontWeight.Bold,
            maxLines = 1,
            overflow = TextOverflow.Clip,
            softWrap = false,
        )
    }
}

@Composable
private fun Toast(message: String?, modifier: Modifier = Modifier) {
    AnimatedContent(
        message,
        modifier = modifier.navigationBarsPadding(),
        transitionSpec = {
            (slideInVertically(tween(450, easing = Motion.Emphasized)) { it } + fadeIn(tween(300)) +
                scaleIn(tween(450, easing = Motion.Decelerate), initialScale = 0.9f)) togetherWith
                (fadeOut(tween(200, easing = Motion.Accelerate)) + scaleOut(tween(200), targetScale = 0.95f))
        },
        label = "toast",
    ) { text ->
        if (text != null) {
            Text(
                text,
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurface,
                modifier = Modifier
                    .padding(horizontal = 24.dp)
                    .shadow(12.dp, CircleShape)
                    .clip(CircleShape)
                    .background(Surface2)
                    .padding(horizontal = 18.dp, vertical = 11.dp),
            )
        }
    }
}
