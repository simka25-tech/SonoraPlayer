package com.sonora.player.ui

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.runtime.collectAsState
import androidx.compose.ui.draw.blur
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.animation.core.spring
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
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.hoverable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.automirrored.rounded.Logout
import androidx.compose.material.icons.rounded.Album
import androidx.compose.material.icons.rounded.DarkMode
import androidx.compose.material.icons.rounded.DownloadForOffline
import androidx.compose.material.icons.rounded.Public
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.History
import androidx.compose.material.icons.rounded.Home
import androidx.compose.material.icons.rounded.LightMode
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.Person
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material.icons.rounded.QueueMusic
import androidx.compose.material.icons.rounded.BarChart
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.sonora.player.AppState
import com.sonora.player.Screen
import com.sonora.player.Section
import com.sonora.player.data.ThemeMode

private val sectionIcons = mapOf(
    Section.Home to Icons.Rounded.Home,
    Section.Search to Icons.Rounded.Search,
    Section.Songs to Icons.Rounded.MusicNote,
    Section.Albums to Icons.Rounded.Album,
    Section.Artists to Icons.Rounded.Person,
    Section.Favorites to Icons.Rounded.Favorite,
    Section.History to Icons.Rounded.History,
    Section.Online to Icons.Rounded.Public,
    Section.Downloads to Icons.Rounded.DownloadForOffline,
    Section.Playlists to Icons.Rounded.QueueMusic,
    Section.Stats to Icons.Rounded.BarChart,
)

/** Главный макет: боковая панель, контент, очередь справа, плеер снизу и полноэкранный режим поверх. */
@Composable
fun MainShell(app: AppState) {
    val holder = rememberSaveableStateHolder()
    val accent = MaterialTheme.colorScheme.primary
    val playing by app.player.state.collectAsState()
    // Когда открыт диалог, интерфейс позади мягко размывается и отступает вглубь.
    val dim by animateFloatAsState(if (app.settingsOpen) 1f else 0f, tween(420, easing = Motion.Standard), label = "dim")
    Box(Modifier.fillMaxSize()) {
        GlassBackdrop(accent, playing.isPlaying, Modifier.fillMaxSize())
        Column(
            Modifier
                .fillMaxSize()
                .graphicsLayer {
                    val sc = 1f - 0.025f * dim
                    scaleX = sc
                    scaleY = sc
                }
                .then(if (dim > 0.01f) Modifier.blur((14 * dim).dp) else Modifier)
                .padding(12.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Row(Modifier.weight(1f), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                Sidebar(app)
                val panel = RoundedCornerShape(26.dp)
                Box(Modifier.weight(1f).fillMaxHeight().glass(panel, strength = 0.8f)) {
                    val screen = app.stack.last()
                    AnimatedContent(
                        screen,
                        transitionSpec = {
                            val dir = if (app.navForward) 1 else -1
                            (fadeIn(tween(380, 80, Motion.Standard)) +
                                scaleIn(tween(520, easing = Motion.Emphasized), initialScale = 0.97f) +
                                slideInHorizontally(tween(520, easing = Motion.Emphasized)) { dir * it / 16 }) togetherWith
                                (fadeOut(tween(180, easing = Motion.Accelerate)) +
                                    scaleOut(tween(260, easing = Motion.Accelerate), targetScale = 1.02f))
                        },
                        label = "screen",
                    ) { s ->
                        holder.SaveableStateProvider(s.toString()) {
                            ScreenContent(app, s)
                        }
                    }
                    androidx.compose.animation.AnimatedVisibility(
                        app.canGoBack,
                        enter = fadeIn() + scaleIn(initialScale = 0.6f),
                        exit = fadeOut() + scaleOut(targetScale = 0.6f),
                        modifier = Modifier.padding(16.dp),
                    ) {
                        Box(Modifier.glass(CircleShape, strength = 1.4f)) {
                            SmallIconButton(
                                Icons.AutoMirrored.Rounded.ArrowBack, "Назад (Alt+←)",
                                tint = MaterialTheme.colorScheme.onSurface, size = 40.dp, iconSize = 22.dp,
                            ) { app.back() }
                        }
                    }
                }
                AnimatedVisibility(
                    app.queueOpen && !app.nowPlayingOpen,
                    enter = slideInHorizontally(tween(380, easing = Motion.Decelerate)) { it } + fadeIn(tween(250)),
                    exit = slideOutHorizontally(tween(260, easing = Motion.Accelerate)) { it } + fadeOut(tween(200)),
                ) {
                    Row {
                        Spacer(Modifier.width(12.dp))
                        QueuePanel(app, Modifier.glass(RoundedCornerShape(26.dp), strength = 0.9f))
                    }
                }
            }
            AnimatedVisibility(
                !app.nowPlayingOpen,
                enter = fadeIn(tween(300)) + slideInVertically(tween(450, easing = Motion.Decelerate)) { it / 2 },
                exit = fadeOut(tween(200)) + slideOutVertically(tween(250, easing = Motion.Accelerate)) { it / 2 },
            ) {
                PlayerBar(app, accent)
            }
        }
        AnimatedVisibility(
            app.nowPlayingOpen,
            enter = slideInVertically(tween(620, easing = Motion.Emphasized)) { it / 3 } +
                scaleIn(tween(620, easing = Motion.Emphasized), initialScale = 0.94f) + fadeIn(tween(380)),
            exit = slideOutVertically(tween(360, easing = Motion.Accelerate)) { it / 3 } +
                scaleOut(tween(360, easing = Motion.Accelerate), targetScale = 0.96f) + fadeOut(tween(260)),
        ) {
            NowPlayingScreen(app, accent)
        }
        Toast(app.toast, Modifier.align(Alignment.BottomCenter).padding(bottom = if (app.nowPlayingOpen) 32.dp else 124.dp))
        if (app.settingsOpen) {
            SettingsDialog(app) { app.settingsOpen = false }
        }
    }
}

@Composable
private fun Sidebar(app: AppState) {
    val accent = MaterialTheme.colorScheme.primary
    val selected = app.section
    val itemHeight = 40.dp
    val indicatorY by animateDpAsState(
        (itemHeight + 2.dp) * selected.ordinal,
        spring(dampingRatio = 0.78f, stiffness = Spring.StiffnessMediumLow),
        label = "navIndicator",
    )
    Column(
        Modifier
            .width(236.dp)
            .fillMaxHeight()
            .glass(RoundedCornerShape(26.dp), strength = 0.9f)
            .padding(horizontal = 14.dp, vertical = 20.dp),
    ) {
        Row(Modifier.padding(start = 8.dp, bottom = 20.dp).appear(0), verticalAlignment = Alignment.CenterVertically) {
            SonoraLogo(Modifier.size(36.dp), playing = true)
            Spacer(Modifier.width(12.dp))
            Text("Sonora", style = MaterialTheme.typography.headlineSmall.copy(fontWeight = FontWeight.Black))
        }
        // На невысоких экранах список пунктов прокручивается, а не налезает на карточку снизу.
        Box(
            Modifier
                .weight(1f)
                .verticalScroll(rememberScrollState()),
        ) {
            // Подсветка выбранного пункта плавно «переезжает» между пунктами и светится.
            Box(
                Modifier
                    .offset(y = indicatorY)
                    .fillMaxWidth()
                    .height(itemHeight)
                    .glass(RoundedCornerShape(12.dp), strength = 0.6f, glow = accent)
                    .background(Brush.horizontalGradient(listOf(accent.copy(alpha = 0.30f), accent.copy(alpha = 0.06f)))),
            ) {
                Box(
                    Modifier
                        .align(Alignment.CenterStart)
                        .width(4.dp)
                        .height(20.dp)
                        .clip(CircleShape)
                        .background(accent),
                )
            }
            Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Section.entries.forEachIndexed { i, section ->
                    Box(Modifier.appear(i + 1, step = 35, distance = 10.dp)) {
                        NavItem(sectionIcons.getValue(section), section.title, section == selected, itemHeight, badge = navBadge(app, section)) {
                            app.select(section)
                        }
                    }
                }
            }
        }
        Spacer(Modifier.height(12.dp))
        Column(
            Modifier
                .fillMaxWidth()
                .appear(Section.entries.size + 1)
                .glass(RoundedCornerShape(18.dp), strength = 0.7f)
                .padding(12.dp),
        ) {
            Text(
                app.source?.title.orEmpty(),
                style = MaterialTheme.typography.labelMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Spacer(Modifier.height(8.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                val dark = IsDark
                AnimatedContent(dark, transitionSpec = { (scaleIn() + fadeIn()) togetherWith (scaleOut() + fadeOut()) }, label = "themeIcon") { d ->
                    SmallIconButton(if (d) Icons.Rounded.LightMode else Icons.Rounded.DarkMode, "Сменить тему (Ctrl+T)", size = 36.dp, iconSize = 20.dp) {
                        app.setThemeMode(if (d) ThemeMode.Light else ThemeMode.Dark)
                    }
                }
                SmallIconButton(Icons.Rounded.Refresh, "Обновить библиотеку (F5)", size = 36.dp, iconSize = 20.dp) { app.loadLibrary() }
                SmallIconButton(Icons.Rounded.Settings, "Настройки (Ctrl+,)", size = 36.dp, iconSize = 20.dp) { app.settingsOpen = true }
                Spacer(Modifier.weight(1f))
                SmallIconButton(Icons.AutoMirrored.Rounded.Logout, "Выйти", size = 36.dp, iconSize = 20.dp) { app.logout() }
            }
        }
    }
}

private fun navBadge(app: AppState, section: Section): String? = when (section) {
    Section.Songs -> app.songsTotal.takeIf { it > 0 }?.toString()
    Section.Favorites -> app.favorites.size.takeIf { it > 0 }?.toString()
    Section.Downloads -> app.downloadProgress.size.takeIf { it > 0 }?.let { "↓$it" }
        ?: app.downloads.size.takeIf { it > 0 }?.toString()
    else -> null
}

@Composable
private fun NavItem(icon: ImageVector, title: String, selected: Boolean, height: androidx.compose.ui.unit.Dp, badge: String?, onClick: () -> Unit) {
    val accent = MaterialTheme.colorScheme.primary
    val (src, hovered) = rememberHover()
    val bg by animateColorAsState(if (hovered && !selected) Glass.copy(alpha = 0.06f) else Color.Transparent, tween(180), label = "navBg")
    val fg by animateColorAsState(
        when {
            selected -> accent
            hovered -> MaterialTheme.colorScheme.onSurface
            else -> MaterialTheme.colorScheme.onSurfaceVariant
        },
        tween(220), label = "navFg",
    )
    val shift by animateDpAsState(if (hovered || selected) 4.dp else 0.dp, spring(0.7f), label = "navShift")
    val iconScale by animateFloatAsState(if (selected) 1.15f else if (hovered) 1.08f else 1f, spring(0.45f, Spring.StiffnessMedium), label = "navIcon")
    Row(
        Modifier
            .fillMaxWidth()
            .height(height)
            .clip(RoundedCornerShape(12.dp))
            .background(bg)
            .hoverable(src)
            .shine(hovered && !selected)
            .handClick(onClick)
            .padding(start = 14.dp + shift, end = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(
            icon, null, tint = fg,
            modifier = Modifier.size(22.dp).graphicsLayer {
                scaleX = iconScale
                scaleY = iconScale
            },
        )
        Spacer(Modifier.width(14.dp))
        Text(
            title,
            color = fg,
            style = MaterialTheme.typography.bodyLarge,
            fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
            modifier = Modifier.weight(1f),
        )
        if (badge != null) {
            Text(badge, style = MaterialTheme.typography.labelSmall.copy(letterSpacing = androidx.compose.ui.unit.TextUnit.Unspecified), color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
}

@Composable
private fun Toast(message: String?, modifier: Modifier) {
    AnimatedVisibility(
        message != null,
        modifier = modifier,
        enter = slideInVertically(spring(dampingRatio = 0.7f, stiffness = Spring.StiffnessMediumLow)) { it } +
            scaleIn(spring(0.6f, Spring.StiffnessMediumLow), initialScale = 0.85f) + fadeIn(),
        exit = slideOutVertically(tween(220)) { it / 2 } + fadeOut(tween(200)),
    ) {
        var last by androidx.compose.runtime.remember { androidx.compose.runtime.mutableStateOf("") }
        if (message != null) last = message
        val shape = CircleShape
        Text(
            last,
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurface,
            modifier = Modifier
                .glass(shape, strength = 1.6f, glow = MaterialTheme.colorScheme.primary)
                .padding(horizontal = 22.dp, vertical = 12.dp),
        )
    }
}
