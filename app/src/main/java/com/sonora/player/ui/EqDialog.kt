package com.sonora.player.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.sonora.player.MainViewModel
import com.sonora.player.player.EqManager

/** Эквалайзер: по ползунку на полосу. Уровни в миллибелах, диапазон зависит от устройства. */
@Composable
fun EqualizerDialog(vm: MainViewModel, onDismiss: () -> Unit) {
    val enabled by vm.eqEnabled.collectAsStateWithLifecycle()
    val savedBands by vm.eqBands.collectAsStateWithLifecycle()

    val count = EqManager.bandCount
    val min = EqManager.minLevel.toFloat()
    val max = EqManager.maxLevel.toFloat()

    var bands by remember {
        mutableStateOf(
            if (savedBands.size >= count) savedBands.take(count)
            else EqManager.currentBands().ifEmpty { List(count) { 0 } },
        )
    }

    fun commit(on: Boolean, levels: List<Int>) = vm.setEq(on, levels)

    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = Surface1,
        shape = RoundedCornerShape(24.dp),
        title = {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                Text("Эквалайзер", Modifier.weight(1f))
                Switch(checked = enabled, onCheckedChange = { commit(it, bands) })
            }
        },
        text = {
            if (EqManager.bandFreqs.isEmpty()) {
                Text(
                    "Эквалайзер станет доступен после начала воспроизведения",
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            } else {
                Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    (0 until count).forEach { band ->
                        Row(
                            Modifier.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Text(
                                EqManager.bandFreqs.getOrElse(band) { "" },
                                style = MaterialTheme.typography.labelSmall,
                            )
                            Slider(
                                value = bands.getOrElse(band) { 0 }.toFloat(),
                                onValueChange = { v ->
                                    bands = bands.toMutableList().also {
                                        while (it.size < count) it.add(0)
                                        it[band] = v.toInt()
                                    }
                                    commit(enabled, bands)
                                },
                                valueRange = min..max,
                                enabled = enabled,
                                modifier = Modifier.weight(1f),
                            )
                            Text(
                                "${(bands.getOrElse(band) { 0 }) / 100}дБ",
                                style = MaterialTheme.typography.labelSmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }
                }
            }
        },
        confirmButton = {
            TextButton(onClick = {
                bands = List(count) { 0 }
                commit(enabled, bands)
            }) { Text("Сброс") }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text("Готово") }
        },
    )
}
