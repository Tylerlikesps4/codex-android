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
import androidx.compose.material3.ListItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.codex.app.data.CodexNativeBridge
import com.codex.app.data.ContinuityIssue
import com.codex.app.data.EntityDocument
import com.codex.app.data.ImportReportModel
import com.codex.app.data.MergeResultModel
import com.codex.app.data.VaultTaskModel
import com.codex.app.ui.theme.CodexThemeMode

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun HomeScreen(
    entities: List<EntityDocument>,
    issues: List<ContinuityIssue>,
    tasks: List<VaultTaskModel>,
    themeMode: CodexThemeMode,
    onThemeModeChange: (CodexThemeMode) -> Unit,
    onQuickCapture: (String) -> Unit,
    onOpenEntity: (EntityDocument) -> Unit,
    onOpenEntityById: (String) -> Unit,
    onOpenDialogueStudio: () -> Unit,
    onOpenTemplateBuilder: () -> Unit,
    onImportCsp2Sample: () -> ImportReportModel,
    onTestSemanticMerge: () -> MergeResultModel
) {
    var captureText by remember { mutableStateOf("") }
    var dialogTitle by remember { mutableStateOf<String?>(null) }
    var dialogMessage by remember { mutableStateOf("") }
    val totalWords = remember(entities) { entities.sumOf { it.wordCount } }

    LazyColumn(
        modifier = Modifier
            .fillMaxSize()
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp)
    ) {
        item {
            ElevatedCard(modifier = Modifier.fillMaxWidth()) {
                Column(modifier = Modifier.padding(16.dp)) {
                    Text("The Glass Citadel", style = MaterialTheme.typography.headlineSmall)
                    Text(
                        "${entities.size} plain-text .md files • $totalWords words • Engine: " +
                            if (CodexNativeBridge.isNativeLoaded) "Rust Native JNI (SQLite+FTS5)" else "Kotlin Preview",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                    Spacer(Modifier.height(10.dp))
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        AssistChip(
                            onClick = {},
                            label = {
                                Text(
                                    if (issues.isEmpty()) "Continuity: Clean" else "${issues.size} Lint Alert(s)"
                                )
                            }
                        )
                        AssistChip(onClick = onOpenDialogueStudio, label = { Text("Character Chat") })
                        AssistChip(onClick = onOpenTemplateBuilder, label = { Text("Template Builder") })
                        AssistChip(
                            onClick = {
                                val r = onImportCsp2Sample()
                                dialogTitle = "CSP2 Tolerant Backup Importer"
                                dialogMessage = "Imported ${r.importedEntities} entity file(s) to Markdown, skipped ${r.skippedCorrupted} malformed record(s) without crashing."
                            },
                            label = { Text("Import CSP2 Demo") }
                        )
                        AssistChip(
                            onClick = {
                                val m = onTestSemanticMerge()
                                dialogTitle = "3-Way Semantic YAML + MD Merge"
                                dialogMessage = "Clean merge: ${m.clean} (${m.conflicts.size} conflicts)\n\n${m.mergedContent}"
                            },
                            label = { Text("Test 3-Way Merge") }
                        )
                    }
                }
            }
        }

        item {
            ElevatedCard(modifier = Modifier.fillMaxWidth()) {
                Column(modifier = Modifier.padding(16.dp)) {
                    Text("Instant Quick Capture", style = MaterialTheme.typography.titleMedium)
                    Spacer(Modifier.height(8.dp))
                    OutlinedTextField(
                        value = captureText,
                        onValueChange = { captureText = it },
                        placeholder = { Text("Jot a spark, dialogue line, or task…") },
                        modifier = Modifier.fillMaxWidth()
                    )
                    Spacer(Modifier.height(8.dp))
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                        Button(
                            enabled = captureText.isNotBlank(),
                            onClick = {
                                onQuickCapture(captureText.trim())
                                captureText = ""
                            }
                        ) {
                            Text("Save to Inbox")
                        }
                    }
                }
            }
        }

        if (tasks.isNotEmpty()) {
            item {
                ElevatedCard(modifier = Modifier.fillMaxWidth()) {
                    Column(modifier = Modifier.padding(14.dp)) {
                        Text("Vault Task Rollup (${tasks.size} open)", style = MaterialTheme.typography.titleSmall)
                        Spacer(Modifier.height(6.dp))
                        tasks.take(5).forEach { task ->
                            Text(
                                text = "☐ ${task.text}  (${task.entityName})",
                                style = MaterialTheme.typography.bodySmall,
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clickable { onOpenEntityById(task.entityId) }
                                    .padding(vertical = 3.dp)
                            )
                        }
                    }
                }
            }
        }

        item {
            Text("Theme & Reading Surface", style = MaterialTheme.typography.titleSmall)
            Spacer(Modifier.height(6.dp))
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                CodexThemeMode.entries.forEach { mode ->
                    FilterChip(
                        selected = themeMode == mode,
                        onClick = { onThemeModeChange(mode) },
                        label = { Text(mode.label) }
                    )
                }
            }
        }

        if (issues.isNotEmpty()) {
            item {
                ElevatedCard(
                    colors = CardDefaults.elevatedCardColors(
                        containerColor = MaterialTheme.colorScheme.errorContainer
                    ),
                    modifier = Modifier.fillMaxWidth()
                ) {
                    Column(modifier = Modifier.padding(14.dp)) {
                        Text("Continuity Linter", style = MaterialTheme.typography.titleSmall)
                        issues.take(3).forEach { issue ->
                            Text("• ${issue.message}", style = MaterialTheme.typography.bodySmall)
                        }
                    }
                }
            }
        }

        item {
            Text("Vault Entities & Notes", style = MaterialTheme.typography.titleMedium)
        }

        items(entities, key = { it.id }) { doc ->
            ElevatedCard(
                modifier = Modifier
                    .fillMaxWidth()
                    .clickable { onOpenEntity(doc) }
            ) {
                ListItem(
                    headlineContent = { Text(doc.name) },
                    supportingContent = { Text("${doc.entityType.uppercase()} • ${doc.relPath}") },
                    trailingContent = { Text("${doc.wordCount}w") }
                )
            }
        }
    }

    dialogTitle?.let { title ->
        AlertDialog(
            onDismissRequest = { dialogTitle = null },
            title = { Text(title) },
            text = { Text(dialogMessage, style = MaterialTheme.typography.bodySmall) },
            confirmButton = {
                TextButton(onClick = { dialogTitle = null }) { Text("OK") }
            }
        )
    }
}
