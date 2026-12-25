package com.codex.app.ui.screens

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Button
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ElevatedCard
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.codex.app.data.CompileResultModel
import com.codex.app.data.ContinuityIssue
import com.codex.app.data.EntityDocument
import com.codex.app.data.OutlineChapterModel
import com.codex.app.data.TimelineItem

private enum class StoryMode(val label: String) {
    PLOT_ORDER("Plot Order (Corkboard)"),
    LORE_TIMELINE("In-World Chronology")
}

/**
 * Dual-Chronology Story Studio wired directly into the Rust Manuscript Compiler
 * (offline EPUB 3, Markdown, Print HTML, and Fountain screenplay).
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun StoryStudioScreen(
    chapters: List<OutlineChapterModel>,
    entities: List<EntityDocument>,
    timeline: List<TimelineItem>,
    issues: List<ContinuityIssue>,
    onOpenSceneWriter: (EntityDocument) -> Unit,
    onOpenEntityById: (String) -> Unit,
    onCompileFormat: (String) -> CompileResultModel
) {
    var mode by remember { mutableStateOf(StoryMode.PLOT_ORDER) }
    var showCompileDialog by remember { mutableStateOf(false) }
    var selectedFormat by remember { mutableStateOf("epub") }
    var compileResult by remember { mutableStateOf<CompileResultModel?>(null) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(16.dp)
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Text("Story Studio", style = MaterialTheme.typography.headlineSmall)
            Button(onClick = {
                compileResult = onCompileFormat(selectedFormat)
                showCompileDialog = true
            }) {
                Text("Compile Book")
            }
        }

        Spacer(Modifier.height(10.dp))

        SingleChoiceSegmentedButtonRow(modifier = Modifier.fillMaxWidth()) {
            StoryMode.entries.forEachIndexed { idx, m ->
                SegmentedButton(
                    selected = mode == m,
                    onClick = { mode = m },
                    shape = SegmentedButtonDefaults.itemShape(idx, StoryMode.entries.size),
                    label = { Text(m.label) }
                )
            }
        }

        if (issues.isNotEmpty()) {
            Spacer(Modifier.height(10.dp))
            ElevatedCard(
                colors = CardDefaults.elevatedCardColors(
                    containerColor = MaterialTheme.colorScheme.errorContainer
                ),
                modifier = Modifier.fillMaxWidth()
            ) {
                Column(modifier = Modifier.padding(12.dp)) {
                    Text(
                        "Continuity Linter (${issues.size} alert)",
                        style = MaterialTheme.typography.titleSmall
                    )
                    issues.take(3).forEach {
                        Text("• ${it.message}", style = MaterialTheme.typography.bodySmall)
                    }
                }
            }
        }

        Spacer(Modifier.height(12.dp))

        if (mode == StoryMode.PLOT_ORDER) {
            LazyColumn(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                chapters.forEach { chapter ->
                    item(key = "hdr_${chapter.id}") {
                        Text(
                            "${chapter.actTitle} • ${chapter.title}",
                            style = MaterialTheme.typography.titleMedium,
                            color = MaterialTheme.colorScheme.primary
                        )
                    }
                    items(chapter.sceneIds, key = { "${chapter.id}_$it" }) { sceneId ->
                        val scene = entities.firstOrNull { it.id == sceneId }
                        if (scene != null) {
                            ElevatedCard(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clickable { onOpenSceneWriter(scene) }
                            ) {
                                Column(modifier = Modifier.padding(14.dp)) {
                                    Row(
                                        modifier = Modifier.fillMaxWidth(),
                                        horizontalArrangement = Arrangement.SpaceBetween
                                    ) {
                                        Text(scene.name, style = MaterialTheme.typography.titleSmall)
                                        AssistChip(
                                            onClick = { onOpenSceneWriter(scene) },
                                            label = { Text(scene.status ?: "draft") }
                                        )
                                    }
                                    Text(
                                        "POV: ${scene.pov ?: "Unassigned"} • In-World Date: ${scene.sceneDate ?: "Undated"} • ${scene.wordCount} words",
                                        style = MaterialTheme.typography.bodySmall,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant
                                    )
                                }
                            }
                        }
                    }
                }
            }
        } else {
            LazyColumn(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                items(timeline, key = { "${it.entityId}_${it.rawDate}_${it.title}" }) { item ->
                    ElevatedCard(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clickable { onOpenEntityById(item.entityId) }
                    ) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(12.dp),
                            horizontalArrangement = Arrangement.SpaceBetween
                        ) {
                            Column(modifier = Modifier.weight(1f)) {
                                Text(
                                    "${item.rawDate} • ${item.track}",
                                    style = MaterialTheme.typography.labelMedium,
                                    color = MaterialTheme.colorScheme.primary
                                )
                                Text(item.title, style = MaterialTheme.typography.titleSmall)
                            }
                            AssistChip(onClick = { onOpenEntityById(item.entityId) }, label = { Text(item.kind) })
                        }
                    }
                }
            }
        }
    }

    if (showCompileDialog) {
        val formats = listOf("epub" to "EPUB 3", "markdown" to "Markdown", "fountain" to "Fountain", "html" to "Print HTML")
        AlertDialog(
            onDismissRequest = { showCompileDialog = false },
            title = { Text("Offline Manuscript Compiler") },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        formats.forEach { (fmt, label) ->
                            FilterChip(
                                selected = selectedFormat == fmt,
                                onClick = {
                                    selectedFormat = fmt
                                    compileResult = onCompileFormat(fmt)
                                },
                                label = { Text(label) }
                            )
                        }
                    }
                    compileResult?.let { res ->
                        Text(
                            "Compiled ${res.format.uppercase()} • ${res.chapters} chapter(s) • ${res.bytes} bytes",
                            style = MaterialTheme.typography.labelMedium,
                            color = MaterialTheme.colorScheme.primary
                        )
                        Text(
                            "Saved to: ${res.outputPath}",
                            style = MaterialTheme.typography.bodySmall
                        )
                        Text(
                            res.preview.take(480) + if (res.preview.length > 480) "\n…" else "",
                            style = MaterialTheme.typography.bodySmall
                        )
                    }
                }
            },
            confirmButton = {
                TextButton(onClick = { showCompileDialog = false }) { Text("Done") }
            }
        )
    }
}
