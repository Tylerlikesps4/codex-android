package com.codex.app.ui.screens

import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.AssistChip
import androidx.compose.material3.ElevatedCard
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.codex.app.data.EntityDocument

private enum class WorldViewMode(val label: String) {
    GALLERY("Gallery"),
    TABLE("Table"),
    KANBAN("Kanban")
}

/**
 * Native SQLite-backed World Explorer with zero plugin startup lag:
 * supports Gallery Cards, Table View, and Kanban Board across all archetypes.
 */
@Composable
fun WorldExplorerScreen(
    entities: List<EntityDocument>,
    onOpenEntity: (EntityDocument) -> Unit,
    onOpenTemplateBuilder: () -> Unit
) {
    val categories = listOf("all", "character", "location", "faction", "item", "scene", "note")
    var selectedCategory by remember { mutableStateOf("all") }
    var viewMode by remember { mutableStateOf(WorldViewMode.GALLERY) }

    val filtered = remember(entities, selectedCategory) {
        if (selectedCategory == "all") entities else entities.filter { it.entityType == selectedCategory }
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(16.dp)
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Text("World Codex", style = MaterialTheme.typography.headlineSmall)
            AssistChip(onClick = onOpenTemplateBuilder, label = { Text("Edit Schemas") })
        }

        Spacer(Modifier.height(8.dp))

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            categories.forEach { cat ->
                FilterChip(
                    selected = selectedCategory == cat,
                    onClick = { selectedCategory = cat },
                    label = { Text(cat.replaceFirstChar { it.uppercase() }) }
                )
            }
        }

        Spacer(Modifier.height(8.dp))

        SingleChoiceSegmentedButtonRow(modifier = Modifier.fillMaxWidth()) {
            WorldViewMode.entries.forEachIndexed { idx, mode ->
                SegmentedButton(
                    selected = viewMode == mode,
                    onClick = { viewMode = mode },
                    shape = SegmentedButtonDefaults.itemShape(idx, WorldViewMode.entries.size),
                    label = { Text(mode.label) }
                )
            }
        }

        Spacer(Modifier.height(12.dp))

        when (viewMode) {
            WorldViewMode.GALLERY -> {
                LazyVerticalGrid(
                    columns = GridCells.Adaptive(minSize = 160.dp),
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                    modifier = Modifier.fillMaxSize()
                ) {
                    items(filtered, key = { it.id }) { doc ->
                        ElevatedCard(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clickable { onOpenEntity(doc) }
                        ) {
                            Column(modifier = Modifier.padding(14.dp)) {
                                Text(
                                    doc.entityType.uppercase(),
                                    style = MaterialTheme.typography.labelSmall,
                                    color = MaterialTheme.colorScheme.primary
                                )
                                Spacer(Modifier.height(4.dp))
                                Text(doc.name, style = MaterialTheme.typography.titleMedium)
                                doc.status?.let {
                                    Text(
                                        "Status: $it",
                                        style = MaterialTheme.typography.bodySmall,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant
                                    )
                                }
                                Spacer(Modifier.height(6.dp))
                                Text(
                                    "${doc.relations.size} relations • ${doc.wordCount} words",
                                    style = MaterialTheme.typography.labelSmall
                                )
                            }
                        }
                    }
                }
            }

            WorldViewMode.TABLE -> {
                LazyColumn(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    items(filtered, key = { it.id }) { doc ->
                        ElevatedCard(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clickable { onOpenEntity(doc) }
                        ) {
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(12.dp),
                                horizontalArrangement = Arrangement.SpaceBetween
                            ) {
                                Column(modifier = Modifier.weight(1f)) {
                                    Text(doc.name, style = MaterialTheme.typography.titleSmall)
                                    Text(doc.entityType, style = MaterialTheme.typography.bodySmall)
                                }
                                Text(doc.status ?: "—", style = MaterialTheme.typography.bodySmall)
                            }
                        }
                    }
                }
            }

            WorldViewMode.KANBAN -> {
                val grouped = filtered.groupBy { it.status ?: "unassigned" }
                LazyColumn(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    grouped.forEach { (lane, docs) ->
                        item(key = "lane_$lane") {
                            Column {
                                Text(
                                    "${lane.uppercase()} (${docs.size})",
                                    style = MaterialTheme.typography.labelLarge,
                                    color = MaterialTheme.colorScheme.primary
                                )
                                Spacer(Modifier.height(6.dp))
                                docs.forEach { doc ->
                                    ElevatedCard(
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .padding(bottom = 6.dp)
                                            .clickable { onOpenEntity(doc) }
                                    ) {
                                        Column(modifier = Modifier.padding(12.dp)) {
                                            Text(doc.name, style = MaterialTheme.typography.titleSmall)
                                            Text(
                                                doc.entityType,
                                                style = MaterialTheme.typography.bodySmall
                                            )
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
