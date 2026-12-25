package com.codex.app.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.ElevatedCard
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
import com.codex.app.data.EntitySchemaSpec
import com.codex.app.data.SchemaFieldSpec

/**
 * Editable Schema Template Builder: every built-in or community-downloaded template is an open
 * `.schema.yaml` that writers can freely fork and extend without losing existing entity data.
 */
@Composable
fun TemplateBuilderScreen(
    schemas: List<EntitySchemaSpec>,
    onSaveSchema: (EntitySchemaSpec) -> Unit,
    onBack: () -> Unit
) {
    var selected by remember(schemas) { mutableStateOf(schemas.firstOrNull()) }
    var newFieldLabel by remember { mutableStateOf("") }
    var newFieldKind by remember { mutableStateOf("short_text") }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(16.dp)
    ) {
        Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
            TextButton(onClick = onBack) { Text("← Back") }
            Text("Editable Schema Templates", style = MaterialTheme.typography.titleLarge)
        }

        Spacer(Modifier.height(10.dp))

        LazyColumn(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            items(schemas, key = { it.id }) { schema ->
                ElevatedCard(modifier = Modifier.fillMaxWidth()) {
                    Column(modifier = Modifier.padding(14.dp)) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween
                        ) {
                            Column {
                                Text(schema.title, style = MaterialTheme.typography.titleMedium)
                                Text(
                                    "${schema.id}.schema.yaml • ${schema.fields.size} fields (editable local fork)",
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant
                                )
                            }
                            TextButton(onClick = { selected = schema }) {
                                Text(if (selected?.id == schema.id) "Editing" else "Customize")
                            }
                        }

                        if (selected?.id == schema.id) {
                            Spacer(Modifier.height(8.dp))
                            schema.fields.forEach { f ->
                                Text("• ${f.label} (${f.kind}) — ${f.section}", style = MaterialTheme.typography.bodySmall)
                            }
                            Spacer(Modifier.height(8.dp))
                            OutlinedTextField(
                                value = newFieldLabel,
                                onValueChange = { newFieldLabel = it },
                                label = { Text("Add Custom Field Label (e.g. 'Magic Affinity')") },
                                modifier = Modifier.fillMaxWidth()
                            )
                            Spacer(Modifier.height(6.dp))
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween
                            ) {
                                Text("Type: $newFieldKind", style = MaterialTheme.typography.labelMedium)
                                Button(
                                    enabled = newFieldLabel.isNotBlank(),
                                    onClick = {
                                        val key = newFieldLabel.trim().lowercase().replace(Regex("[^a-z0-9]+"), "_")
                                        val updated = schema.copy(
                                            fields = schema.fields + SchemaFieldSpec(
                                                key = key,
                                                label = newFieldLabel.trim(),
                                                kind = newFieldKind,
                                                section = "Custom"
                                            )
                                        )
                                        onSaveSchema(updated)
                                        selected = updated
                                        newFieldLabel = ""
                                    }
                                ) {
                                    Text("Add Field")
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
