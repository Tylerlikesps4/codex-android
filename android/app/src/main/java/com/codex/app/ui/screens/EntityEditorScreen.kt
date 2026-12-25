package com.codex.app.ui.screens

import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Button
import androidx.compose.material3.ElevatedCard
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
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
import com.codex.app.data.BacklinksBundle
import com.codex.app.data.EntityDocument
import com.codex.app.data.UnlinkedMentionModel

private enum class EditorMode(val label: String) {
    SHEET("Sheet Mode"),
    MARKDOWN("Markdown Mode")
}

/**
 * Dual-Mode Editor wired to Rust SQLite + Atomic Snapshot persistence:
 * - Sheet Mode: Structured attributes, typed relations, calendar dates.
 * - Markdown Mode: Fast native editor with [[wikilinks]], smart toolbar,
 *   contextual Backlinks, and one-tap Unlinked Mentions auto-linking.
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun EntityEditorScreen(
    entity: EntityDocument,
    linksBundle: BacklinksBundle,
    onSave: (EntityDocument) -> Unit,
    onPeekEntityByName: (String) -> Unit,
    onOpenEntityById: (String) -> Unit,
    onConvertUnlinkedMention: (UnlinkedMentionModel) -> Unit,
    onBack: () -> Unit
) {
    var mode by remember(entity.id) {
        mutableStateOf(if (entity.entityType == "note") EditorMode.MARKDOWN else EditorMode.SHEET)
    }
    var name by remember(entity.id) { mutableStateOf(entity.name) }
    var status by remember(entity.id) { mutableStateOf(entity.status ?: "") }
    var birthDate by remember(entity.id) { mutableStateOf(entity.birthDate ?: "") }
    var deathDate by remember(entity.id) { mutableStateOf(entity.deathDate ?: "") }
    var body by remember(entity.id) { mutableStateOf(entity.body) }
    var savedBanner by remember(entity.id) { mutableStateOf<String?>(null) }

    fun persist() {
        onSave(
            entity.copy(
                name = name.ifBlank { entity.name },
                status = status.ifBlank { null },
                birthDate = birthDate.ifBlank { null },
                deathDate = deathDate.ifBlank { null },
                body = body
            )
        )
        savedBanner = "Saved atomically + snapshot indexed"
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(16.dp)
            .verticalScroll(rememberScrollState())
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            TextButton(onClick = {
                persist()
                onBack()
            }) { Text("← Back") }

            Button(onClick = { persist() }) { Text("Save Atomic") }
        }

        savedBanner?.let {
            Text(it, style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.primary)
            Spacer(Modifier.height(4.dp))
        }

        SingleChoiceSegmentedButtonRow(modifier = Modifier.fillMaxWidth()) {
            EditorMode.entries.forEachIndexed { idx, m ->
                SegmentedButton(
                    selected = mode == m,
                    onClick = { mode = m },
                    shape = SegmentedButtonDefaults.itemShape(idx, EditorMode.entries.size),
                    label = { Text(m.label) }
                )
            }
        }

        Spacer(Modifier.height(14.dp))

        if (mode == EditorMode.SHEET) {
            OutlinedTextField(
                value = name,
                onValueChange = { name = it },
                label = { Text("Name") },
                modifier = Modifier.fillMaxWidth()
            )
            Spacer(Modifier.height(8.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth()) {
                OutlinedTextField(
                    value = status,
                    onValueChange = { status = it },
                    label = { Text("Status") },
                    modifier = Modifier.weight(1f)
                )
                OutlinedTextField(
                    value = birthDate,
                    onValueChange = { birthDate = it },
                    label = { Text("Birth / Origin Date") },
                    modifier = Modifier.weight(1f)
                )
            }
            Spacer(Modifier.height(8.dp))
            OutlinedTextField(
                value = deathDate,
                onValueChange = { deathDate = it },
                label = { Text("Death / End Date (checked by Continuity Linter)") },
                modifier = Modifier.fillMaxWidth()
            )

            if (entity.stats.isNotEmpty()) {
                Spacer(Modifier.height(12.dp))
                Text("Schema Attributes", style = MaterialTheme.typography.titleSmall)
                Spacer(Modifier.height(6.dp))
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    entity.stats.forEach { (k, v) ->
                        AssistChip(onClick = { onPeekEntityByName(v) }, label = { Text("$k: $v") })
                    }
                }
            }

            if (entity.relations.isNotEmpty()) {
                Spacer(Modifier.height(12.dp))
                Text("Typed Relations (Tap to Lore Peek)", style = MaterialTheme.typography.titleSmall)
                Spacer(Modifier.height(6.dp))
                entity.relations.forEach { rel ->
                    ElevatedCard(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(bottom = 6.dp)
                            .clickable { onPeekEntityByName(rel.target) }
                    ) {
                        Column(modifier = Modifier.padding(12.dp)) {
                            Text("${rel.kind.uppercase()} → ${rel.target}", style = MaterialTheme.typography.titleSmall)
                            rel.span?.let { Text("Era span: $it", style = MaterialTheme.typography.labelSmall) }
                            rel.note?.let { Text(it, style = MaterialTheme.typography.bodySmall) }
                        }
                    }
                }
            }

            Spacer(Modifier.height(12.dp))
            OutlinedTextField(
                value = body,
                onValueChange = { body = it },
                label = { Text("Notes & Lore Sections (Markdown)") },
                minLines = 6,
                modifier = Modifier.fillMaxWidth()
            )
        } else {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                AssistChip(onClick = { body += " [[Aria Vance]]" }, label = { Text("+ [[Link]]") })
                AssistChip(onClick = { body += "\n## " }, label = { Text("H2") })
                AssistChip(onClick = { body += "\n- [ ] " }, label = { Text("Task") })
                AssistChip(onClick = { body += "\n> [!note] " }, label = { Text("Callout") })
                AssistChip(onClick = { body += " #lore" }, label = { Text("#Tag") })
            }
            Spacer(Modifier.height(8.dp))
            OutlinedTextField(
                value = body,
                onValueChange = { body = it },
                label = { Text(entity.relPath) },
                minLines = 14,
                modifier = Modifier.fillMaxWidth()
            )
        }

        Spacer(Modifier.height(16.dp))
        HorizontalDivider()
        Spacer(Modifier.height(10.dp))

        Text("Linked Backlinks (${linksBundle.backlinks.size})", style = MaterialTheme.typography.titleSmall)
        Spacer(Modifier.height(6.dp))
        if (linksBundle.backlinks.isEmpty()) {
            Text(
                "No incoming [[wikilinks]] yet.",
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
        } else {
            linksBundle.backlinks.forEach { hit ->
                ElevatedCard(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(bottom = 6.dp)
                        .clickable { onOpenEntityById(hit.sourceId) }
                ) {
                    Column(modifier = Modifier.padding(10.dp)) {
                        Text("← ${hit.sourceName} (L${hit.line})", style = MaterialTheme.typography.labelLarge)
                        Text(hit.context, style = MaterialTheme.typography.bodySmall, maxLines = 2)
                    }
                }
            }
        }

        if (linksBundle.unlinked.isNotEmpty()) {
            Spacer(Modifier.height(12.dp))
            Text("Unlinked Mentions (${linksBundle.unlinked.size})", style = MaterialTheme.typography.titleSmall)
            Spacer(Modifier.height(6.dp))
            linksBundle.unlinked.forEach { mention ->
                ElevatedCard(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(bottom = 6.dp)
                ) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(10.dp),
                        horizontalArrangement = Arrangement.SpaceBetween
                    ) {
                        Column(modifier = Modifier.weight(1f)) {
                            Text("${mention.sourceName} • \"${mention.matchedTerm}\"", style = MaterialTheme.typography.labelLarge)
                            Text(mention.context, style = MaterialTheme.typography.bodySmall, maxLines = 2)
                        }
                        OutlinedButton(onClick = { onConvertUnlinkedMention(mention) }) {
                            Text("Link")
                        }
                    }
                }
            }
        }
    }
}
