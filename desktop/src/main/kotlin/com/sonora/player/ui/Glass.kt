package com.sonora.player.ui

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.animateIntAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawOutline
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

/**
 * Живой фон всего приложения: несколько крупных размытых «пятен» в цвет обложки плавно дрейфуют,
 * а во время воспроизведения мягко пульсируют. Поверх него лежат стеклянные панели.
 */
@Composable
fun GlassBackdrop(accent: Color, playing: Boolean, modifier: Modifier = Modifier) {
    val transition = rememberInfiniteTransition(label = "backdrop")
    val phase by transition.animateFloat(
        0f, (2 * PI).toFloat(), infiniteRepeatable(tween(48_000, easing = LinearEasing)), label = "backdropPhase",
    )
    val pulse by transition.animateFloat(
        0f, 1f, infiniteRepeatable(tween(2200, easing = FastOutSlowInEasing), RepeatMode.Reverse), label = "backdropPulse",
    )
    val energy by animateFloatAsState(if (playing) 1f else 0f, tween(1200), label = "backdropEnergy")
    val bg = Bg
    val dark = IsDark
    val base = if (dark) 0.42f else 0.30f
    val blobs = listOf(accent, Violet, Teal, accent)
    Canvas(modifier) {
        drawRect(bg)
        blobs.forEachIndexed { i, c ->
            val a = phase * (if (i % 2 == 0) 1f else -1f) + i * 1.7f
            val center = Offset(
                size.width * (0.5f + 0.42f * cos(a + i)),
                size.height * (0.45f + 0.40f * sin(a * 1.4f + i * 0.8f)),
            )
            val r = size.maxDimension * (0.42f + 0.06f * sin(a * 2f) + 0.04f * pulse * energy)
            val alpha = base * (if (i == 3) 0.6f else 1f) * (0.85f + 0.15f * pulse * energy)
            drawCircle(Brush.radialGradient(listOf(c.copy(alpha = alpha), Color.Transparent), center, r), r, center)
        }
        // Мягкая виньетка собирает взгляд к центру и добавляет глубины.
        drawRect(
            Brush.radialGradient(
                listOf(Color.Transparent, bg.copy(alpha = if (dark) 0.55f else 0.35f)),
                Offset(size.width / 2, size.height / 2),
                size.maxDimension * 0.75f,
            ),
        )
    }
}

/**
 * Стеклянная панель: полупрозрачная заливка, верхний блик, светящаяся градиентная рамка.
 * [glow] подмешивает акцентный цвет в рамку — для активных элементов.
 */
fun Modifier.glass(
    shape: Shape,
    strength: Float = 1f,
    glow: Color = Color.Transparent,
    border: Dp = 1.dp,
): Modifier = composed {
    val dark = IsDark
    val fill = if (dark) Color.White.copy(alpha = 0.055f * strength) else Color.White.copy(alpha = 0.55f * strength)
    val tint = if (dark) Color(0xFF0B0B12).copy(alpha = 0.35f * strength) else Color.White.copy(alpha = 0.2f * strength)
    val edgeTop = if (dark) Color.White.copy(alpha = 0.22f) else Color.White.copy(alpha = 0.95f)
    val edgeBottom = if (dark) Color.White.copy(alpha = 0.04f) else Color(0xFF1A1A2E).copy(alpha = 0.08f)
    this
        .graphicsLayer {
            this.shape = shape
            clip = false
            shadowElevation = 24f * strength
            ambientShadowColor = Color.Black.copy(alpha = if (dark) 0.6f else 0.12f)
            spotShadowColor = Color.Black.copy(alpha = if (dark) 0.6f else 0.12f)
        }
        .clip(shape)
        .drawBehind {
            val outline = shape.createOutline(size, layoutDirection, this)
            drawOutline(outline, tint)
            drawOutline(outline, fill)
            // Блик: светлая полоса сверху, как на настоящем стекле.
            drawOutline(
                outline,
                Brush.verticalGradient(
                    listOf(Color.White.copy(alpha = if (dark) 0.07f else 0.35f), Color.Transparent),
                    endY = size.height * 0.45f,
                ),
            )
        }
        .drawWithContent {
            drawContent()
            val outline = shape.createOutline(size, layoutDirection, this)
            val px = border.toPx()
            drawOutline(
                outline,
                Brush.linearGradient(listOf(edgeTop, glow.copy(alpha = glow.alpha * 0.8f), edgeBottom), Offset.Zero, Offset(size.width, size.height)),
                style = Stroke(px * 2),
            )
        }
}

/** Пробегающий по элементу световой блик при наведении. */
fun Modifier.shine(active: Boolean): Modifier = composed {
    val progress = remember { Animatable(-0.4f) }
    LaunchedEffect(active) {
        if (active) {
            progress.snapTo(-0.4f)
            progress.animateTo(1.4f, tween(900, easing = FastOutSlowInEasing))
        }
    }
    drawWithContent {
        drawContent()
        val p = progress.value
        if (p > -0.4f && p < 1.4f) {
            val x = size.width * p
            drawRect(
                Brush.linearGradient(
                    listOf(Color.Transparent, Color.White.copy(alpha = 0.18f), Color.Transparent),
                    Offset(x - size.width * 0.3f, 0f),
                    Offset(x + size.width * 0.3f, size.height),
                ),
                blendMode = BlendMode.Plus,
            )
        }
    }
}

/**
 * Каскадное появление: элемент выплывает снизу и проявляется с задержкой по [index].
 * Анимация проигрывается один раз — при первом показе элемента.
 */
fun Modifier.appear(index: Int = 0, step: Int = 45, distance: Dp = 18.dp): Modifier = composed {
    var shown by remember { mutableStateOf(false) }
    val delay = (index.coerceAtMost(12) * step)
    val t by animateFloatAsState(
        if (shown) 1f else 0f,
        if (shown) tween(520, delay, Motion.Decelerate) else tween(0),
        label = "appear",
    )
    LaunchedEffect(Unit) { shown = true }
    graphicsLayer {
        alpha = t
        translationY = (1f - t) * distance.toPx()
        val s = 0.96f + 0.04f * t
        scaleX = s
        scaleY = s
    }
}

/** Пружинящее «поднятие» при наведении. */
fun Modifier.hoverLift(hovered: Boolean, scale: Float = 1.03f): Modifier = composed {
    val s by animateFloatAsState(if (hovered) scale else 1f, spring(0.55f, Spring.StiffnessMediumLow), label = "lift")
    graphicsLayer {
        scaleX = s
        scaleY = s
    }
}

/** Число, которое плавно «набегает» до нового значения. */
@Composable
fun animatedCount(target: Int): Int {
    val v by animateIntAsState(target, tween(1100, easing = Motion.Decelerate), label = "count")
    return v
}

/**
 * Пульсирующее цветное свечение за обложкой; при воспроизведении «дышит» в такт,
 * на паузе гаснет.
 */
@Composable
fun CoverGlow(color: Color, playing: Boolean, modifier: Modifier = Modifier, content: @Composable () -> Unit) {
    val transition = rememberInfiniteTransition(label = "glow")
    val pulse by transition.animateFloat(0f, 1f, infiniteRepeatable(tween(1800, easing = FastOutSlowInEasing), RepeatMode.Reverse), label = "glowPulse")
    val spin by transition.animateFloat(0f, 360f, infiniteRepeatable(tween(14_000, easing = LinearEasing)), label = "glowSpin")
    val energy by animateFloatAsState(if (playing) 1f else 0.25f, tween(900), label = "glowEnergy")
    Box(
        modifier.drawBehind {
            val c = Offset(size.width / 2, size.height / 2)
            val r = size.minDimension * (0.62f + 0.06f * pulse * energy)
            drawCircle(
                Brush.radialGradient(listOf(color.copy(alpha = 0.55f * energy), Color.Transparent), c, r),
                r, c,
            )
            // Медленно вращающееся кольцо-ореол.
            val ring = size.minDimension * 0.56f
            val rad = spin / 180f * PI.toFloat()
            drawCircle(
                Brush.sweepGradient(
                    listOf(Color.Transparent, color.copy(alpha = 0.35f * energy), Violet.copy(alpha = 0.25f * energy), Color.Transparent),
                    Offset(c.x + cos(rad) * 4f, c.y + sin(rad) * 4f),
                ),
                ring, c, style = Stroke(size.minDimension * 0.03f),
            )
        },
    ) { content() }
}

/** Линия-разделитель с затуханием к краям. */
@Composable
fun GlassDivider(modifier: Modifier = Modifier) {
    val c = Glass
    Canvas(modifier) {
        drawLine(
            Brush.horizontalGradient(listOf(Color.Transparent, c.copy(alpha = 0.14f), Color.Transparent)),
            Offset(0f, size.height / 2), Offset(size.width, size.height / 2), strokeWidth = size.height,
        )
    }
}

/** Полупрозрачная «матовая» подложка для закреплённых заголовков списков. */
fun Modifier.frostedHeader(): Modifier = composed {
    val bg = Bg
    drawBehind {
        drawRect(Brush.verticalGradient(listOf(bg.copy(alpha = 0.92f), bg.copy(alpha = 0.78f))))
    }
}
