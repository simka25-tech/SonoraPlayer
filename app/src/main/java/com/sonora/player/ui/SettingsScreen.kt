package com.sonora.player.ui

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.Logout
import androidx.compose.material.icons.rounded.BrightnessAuto
import androidx.compose.material.icons.rounded.Cloud
import androidx.compose.material.icons.rounded.DarkMode
import androidx.compose.material.icons.rounded.DeleteSweep
import androidx.compose.material.icons.rounded.LightMode
import androidx.compose.material.icons.rounded.Palette
import androidx.compose.material.icons.rounded.Transform
import androidx.compose.material.icons.rounded.SystemUpdateAlt
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.sonora.player.MainViewModel
import com.sonora.player.data.SynologySource
import com.sonora.player.data.ThemeMode
import kotlin.math.abs
import androidx.compose.material.icons.rounded.BarChart
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.SwapHoriz
import androidx.compose.material3.Slider
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue

/** Полноэкранные параметры вместо нижней шторки — корневая вкладка нижней панели. */
@Composable
fun SettingsScreen(vm: MainViewModel, bottomPad: Dp) {
    var eqOpen by remember { mutableStateOf(false) }
    val settings by vm.settings.collectAsStateWithLifecycle()
    Column(
        Modifier
            .fillMaxSize()
            .statusBarsPadding()
            .verticalScroll(rememberScrollState())
            .padding(start = 20.dp, end = 20.dp, top = 16.dp, bottom = bottomPad),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        Text("Параметры", style = MaterialTheme.typography.headlineMedium, modifier = Modifier.padding(bottom = 4.dp))
        SettingRow(Icons.Rounded.Cloud, "Источник", vm.source?.title.orEmpty())
        ThemeSelector(settings.themeMode, vm::setThemeMode)
        SettingRow(Icons.Rounded.Palette, "Цвета из обложки", "Интерфейс подстраивается под текущий трек") {
            Switch(settings.dynamicColors, vm::setDynamicColors)
        }
        if (vm.source is SynologySource) {
            SettingRow(Icons.Rounded.Transform, "Перекодировать в MP3", "Меньше трафика, играет любые форматы. Для новых треков в очереди") {
                Switch(settings.transcode, vm::setTranscode)
            }
        }
        SettingRow(Icons.Rounded.DeleteSweep, "Очистить историю", "Недавние и «Чаще всего»", onClick = vm::clearHistory)
        SettingRow(
            Icons.Rounded.BarChart, "Статистика", "Топы треков, исполнителей, время прослушивания",
            onClick = vm::openStats,
        )
        SettingRow(
            Icons.Rounded.GraphicEq, "Эквалайзер", "Настройка частотных полос",
            onClick = { eqOpen = true },
        )
        CrossfadeRow(vm)
        SettingRow(
            Icons.Rounded.SystemUpdateAlt, "Проверить обновления", "Версия 1.4.2 — поиск новой на GitHub",
            onClick = { vm.checkForUpdate(manual = true) },
        )
        SettingRow(
            Icons.AutoMirrored.Rounded.Logout, "Выйти", "Вернуться к экрану входа",
            tint = MaterialTheme.colorScheme.error,
            onClick = vm::logout,
        )
        Text(
            "Sonora 1.4.2",
            Modifier.fillMaxWidth(),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            textAlign = TextAlign.Center,
        )
    }

    if (eqOpen) {
        EqualizerDialog(vm) { eqOpen = false }
    }
}


/** Сегментированный выбор темы с плавно скользящим индикатором. */
@Composable
fun ThemeSelector(mode: ThemeMode, onSelect: (ThemeMode) -> Unit) {
    val options = listOf(
        Triple(ThemeMode.System, "Системная", Icons.Rounded.BrightnessAuto),
        Triple(ThemeMode.Light, "Светлая", Icons.Rounded.LightMode),
        Triple(ThemeMode.Dark, "Тёмная", Icons.Rounded.DarkMode),
    )
    val selected = options.indexOfFirst { it.first == mode }.coerceAtLeast(0)
    val position by animateFloatAsState(selected.toFloat(), tween(450, easing = Motion.Emphasized), label = "themeIndicator")
    val accent = MaterialTheme.colorScheme.primary
    Column {
        Text(
            "Тема",
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.padding(start = 4.dp, bottom = 6.dp),
        )
        Row(
            Modifier
                .fillMaxWidth()
                .height(52.dp)
                .clip(RoundedCornerShape(16.dp))
                .background(Surface2)
                .drawBehind {
                    val w = size.width / options.size
                    val inset = 4.dp.toPx()
                    drawRoundRect(
                        color = accent,
                        topLeft = Offset(w * position + inset, inset),
                        size = androidx.compose.ui.geometry.Size(w - inset * 2, size.height - inset * 2),
                        cornerRadius = androidx.compose.ui.geometry.CornerRadius(12.dp.toPx()),
                    )
                },
        ) {
            options.forEachIndexed { i, (m, label, icon) ->
                val fraction = (1f - abs(position - i)).coerceIn(0f, 1f)
                val fg = lerp(MaterialTheme.colorScheme.onSurfaceVariant, MaterialTheme.colorScheme.onPrimary, fraction)
                Row(
                    Modifier
                        .weight(1f)
                        .fillMaxHeight()
                        .clip(RoundedCornerShape(12.dp))
                        .clickable { onSelect(m) },
                    horizontalArrangement = Arrangement.Center,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(icon, null, tint = fg, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(6.dp))
                    Text(label, color = fg, style = MaterialTheme.typography.labelLarge)
                }
            }
        }
    }
}

@Composable
fun SettingRow(
    icon: ImageVector,
    title: String,
    subtitle: String,
    tint: Color = MaterialTheme.colorScheme.primary,
    onClick: (() -> Unit)? = null,
    trailing: (@Composable () -> Unit)? = null,
) {
    Row(
        Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(16.dp))
            .then(if (onClick != null) Modifier.clickable(onClick = onClick) else Modifier)
            .background(Surface2)
            .padding(14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            Modifier
                .size(40.dp)
                .clip(CircleShape)
                .background(tint.copy(alpha = 0.15f)),
            contentAlignment = Alignment.Center,
        ) {
            Icon(icon, null, tint = tint)
        }
        Column(
            Modifier
                .weight(1f)
                .padding(horizontal = 14.dp),
        ) {
            Text(title, style = MaterialTheme.typography.bodyLarge, fontWeight = FontWeight.SemiBold)
            Text(subtitle, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
        trailing?.invoke()
    }
}

/** Выбор длительности кроссфейда. */
@Composable
private fun CrossfadeRow(vm: MainViewModel) {
    val sec by vm.crossfadeSec.collectAsStateWithLifecycle()
    Column(Modifier.padding(horizontal = 4.dp, vertical = 2.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Icon(
                Icons.Rounded.SwapHoriz, null,
                tint = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.size(22.dp),
            )
            Spacer(Modifier.width(14.dp))
            Column(Modifier.weight(1f)) {
                Text("Кроссфейд", style = MaterialTheme.typography.bodyLarge)
                Text(
                    if (sec == 0) "Выключен — короткое затухание" else "$sec сек перетекания треков",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
        Slider(
            value = sec.toFloat(),
            onValueChange = { vm.setCrossfade(it.toInt()) },
            valueRange = 0f..12f,
            steps = 11,
        )
    }
}
