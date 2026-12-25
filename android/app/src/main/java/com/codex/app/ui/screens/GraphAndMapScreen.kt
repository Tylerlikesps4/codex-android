package com.codex.app.ui.screens

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.ElevatedCard
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp
import com.codex.app.data.EntityDocument
import com.codex.app.data.GraphSnapshotModel
import com.codex.app.data.MapPinModel
import kotlin.math.hypot

private enum class VisualCanvasTab(val label: String) {
    RELATIONS("Relationship Web"),
    WORLD_MAP("World Map Pins")
}

/**
 * GPU-accelerated Compose Canvas powered by Rust force-directed layout (`codex-core::graph`):
 * 1. Typed Relationship Web + Era Timeline Scrubber + Knowledge Graph toggle.
 * 2. Interactive World Map with tap-to-drop [[Location]] pins.
 */
@Composable
fun GraphAndMapScreen(
    entities: List<EntityDocument>,
    mapPins: List<MapPinModel>,
    buildGraph: (atDate: String?, typedOnly: Boolean) -> GraphSnapshotModel,
    onAddPin: (MapPinModel) -> Unit,
    onOpenEntity: (EntityDocument) -> Unit
) {
    var tab by remember { mutableStateOf(VisualCanvasTab.RELATIONS) }
    var eraYear by remember { mutableFloatStateOf(411f) }
    var typedOnly by remember { mutableStateOf(true) }
    var selectedInfo by remember { mutableStateOf("Scrub the era slider to watch relationships shift across years.") }

    val scrubbedDate = remember(eraYear) { "3A-${eraYear.toInt()}-06-01" }
    val snapshot = remember(entities, scrubbedDate, typedOnly) {
        buildGraph(scrubbedDate, typedOnly)
    }

    val primaryColor = MaterialTheme.colorScheme.primary
    val secondaryColor = MaterialTheme.colorScheme.tertiary
    val surfaceBg = MaterialTheme.colorScheme.surfaceVariant

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(16.dp)
    ) {
        Text("Graph & World Map", style = MaterialTheme.typography.headlineSmall)
        Spacer(Modifier.height(8.dp))

        SingleChoiceSegmentedButtonRow(modifier = Modifier.fillMaxWidth()) {
            VisualCanvasTab.entries.forEachIndexed { idx, t ->
                SegmentedButton(
                    selected = tab == t,
                    onClick = { tab = t },
                    shape = SegmentedButtonDefaults.itemShape(idx, VisualCanvasTab.entries.size),
                    label = { Text(t.label) }
                )
            }
        }

        Spacer(Modifier.height(8.dp))

        if (tab == VisualCanvasTab.RELATIONS) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Text(
                    "Era Scrubber: $scrubbedDate (${snapshot.edges.size} active edges)",
                    style = MaterialTheme.typography.labelLarge
                )
                FilterChip(
                    selected = typedOnly,
                    onClick = { typedOnly = !typedOnly },
                    label = { Text(if (typedOnly) "Typed Only" else "All Links") }
                )
            }
            Slider(
                value = eraYear,
                onValueChange = { eraYear = it },
                valueRange = 400f..412f
            )

            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f)
                    .background(surfaceBg, MaterialTheme.shapes.large)
            ) {
                Canvas(
                    modifier = Modifier
                        .fillMaxSize()
                        .pointerInput(snapshot) {
                            detectTapGestures { tap ->
                                val projected = projectNodes(snapshot, size.width.toFloat(), size.height.toFloat())
                                for (node in snapshot.nodes) {
                                    val pt = projected[node.id] ?: continue
                                    if (hypot(tap.x - pt.x, tap.y - pt.y) <= 42f) {
                                        selectedInfo = "${node.label} (${node.entityType}) • degree ${node.degree}"
                                        entities.firstOrNull { it.id == node.id }?.let(onOpenEntity)
                                        break
                                    }
                                }
                            }
                        }
                ) {
                    val projected = projectNodes(snapshot, size.width, size.height)

                    for (edge in snapshot.edges) {
                        val start = projected[edge.source] ?: continue
                        val end = projected[edge.target] ?: continue
                        val edgeColor = when {
                            !edge.typed -> Color(0x66888888)
                            edge.kind.equals("rival", true) || edge.kind.equals("defector", true) -> Color(0xFFD32F2F)
                            edge.kind.equals("mentor", true) || edge.kind.equals("apprentice", true) -> Color(0xFF1976D2)
                            else -> secondaryColor
                        }
                        drawLine(
                            color = edgeColor,
                            start = start,
                            end = end,
                            strokeWidth = if (edge.typed) 5f else 2.5f
                        )
                    }

                    for (node in snapshot.nodes) {
                        val pt = projected[node.id] ?: continue
                        val nodeColor = when (node.entityType) {
                            "character" -> primaryColor
                            "location" -> Color(0xFF2E7D32)
                            "faction" -> Color(0xFFC62828)
                            "item" -> Color(0xFFE65100)
                            "scene" -> Color(0xFF1565C0)
                            else -> secondaryColor
                        }
                        val radius = (18f + node.degree * 2.5f).coerceAtMost(32f)
                        drawCircle(color = nodeColor, radius = radius, center = pt)
                        drawCircle(color = Color.White, radius = 6f, center = pt)
                    }
                }
            }
        } else {
            Text(
                "Tap anywhere on the map canvas to drop a new [[Location]] pin (${mapPins.size} pins).",
                style = MaterialTheme.typography.bodySmall
            )
            Spacer(Modifier.height(6.dp))
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f)
                    .background(Color(0xFF1D2A35), MaterialTheme.shapes.large)
            ) {
                Canvas(
                    modifier = Modifier
                        .fillMaxSize()
                        .pointerInput(mapPins) {
                            detectTapGestures { tap ->
                                val xf = (tap.x / size.width).coerceIn(0.05f, 0.95f)
                                val yf = (tap.y / size.height).coerceIn(0.05f, 0.95f)
                                onAddPin(
                                    MapPinModel(
                                        id = "pin_${System.currentTimeMillis()}",
                                        locationId = "loc_glass_citadel",
                                        label = "Landmark #${mapPins.size + 1}",
                                        xFraction = xf,
                                        yFraction = yf,
                                        note = "Dropped pin at (${(xf * 100).toInt()}%, ${(yf * 100).toInt()}%)"
                                    )
                                )
                                selectedInfo = "Dropped new Location Pin #${mapPins.size + 1}!"
                            }
                        }
                ) {
                    val step = size.width / 8f
                    for (i in 1..7) {
                        drawLine(Color(0x22FFFFFF), Offset(step * i, 0f), Offset(step * i, size.height), 1f)
                        drawLine(Color(0x22FFFFFF), Offset(0f, step * i), Offset(size.width, step * i), 1f)
                    }

                    for (i in 0 until mapPins.size - 1) {
                        val a = mapPins[i]
                        val b = mapPins[i + 1]
                        drawLine(
                            color = Color(0xAAFFCA28),
                            start = Offset(a.xFraction * size.width, a.yFraction * size.height),
                            end = Offset(b.xFraction * size.width, b.yFraction * size.height),
                            strokeWidth = 4f
                        )
                    }

                    for (pin in mapPins) {
                        val pt = Offset(pin.xFraction * size.width, pin.yFraction * size.height)
                        drawCircle(color = Color(0xFFFFCA28), radius = 18f, center = pt)
                        drawCircle(color = Color(0xFF1D2A35), radius = 6f, center = pt)
                    }
                }
            }
        }

        Spacer(Modifier.height(10.dp))
        ElevatedCard(modifier = Modifier.fillMaxWidth()) {
            Column(modifier = Modifier.padding(12.dp)) {
                Text(selectedInfo, style = MaterialTheme.typography.bodySmall)
                if (tab == VisualCanvasTab.RELATIONS && snapshot.edges.isNotEmpty()) {
                    Spacer(Modifier.height(4.dp))
                    Text(
                        snapshot.edges.take(3).joinToString("  •  ") { "${it.kind}${it.span?.let { s -> " ($s)" } ?: ""}" },
                        style = MaterialTheme.typography.labelSmall,
                        color = MaterialTheme.colorScheme.primary
                    )
                }
            }
        }
    }
}

private fun projectNodes(
    snapshot: GraphSnapshotModel,
    width: Float,
    height: Float
): Map<String, Offset> {
    if (snapshot.nodes.isEmpty()) return emptyMap()
    val minX = snapshot.nodes.minOf { it.x }
    val maxX = snapshot.nodes.maxOf { it.x }
    val minY = snapshot.nodes.minOf { it.y }
    val maxY = snapshot.nodes.maxOf { it.y }
    val spanX = (maxX - minX).coerceAtLeast(1f)
    val spanY = (maxY - minY).coerceAtLeast(1f)
    val pad = 56f
    val drawW = (width - pad * 2).coerceAtLeast(1f)
    val drawH = (height - pad * 2).coerceAtLeast(1f)

    return snapshot.nodes.associate { n ->
        val px = pad + ((n.x - minX) / spanX) * drawW
        val py = pad + ((n.y - minY) / spanY) * drawH
        n.id to Offset(px, py)
    }
}
