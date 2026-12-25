package com.codex.app.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.codex.app.data.EntityDocument

/**
 * Swipe-up "Lore Peek" Drawer: inspect any linked [[Character]], [[Location]], or [[Item]]
 * mid-sentence while writing a scene without leaving the editor.
 */
@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun LorePeekSheet(
    entity: EntityDocument,
    onOpenFull: (EntityDocument) -> Unit,
    onDismiss: () -> Unit
) {
    ModalBottomSheet(onDismissRequest = onDismiss) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 20.dp, vertical = 8.dp)
        ) {
            Text(
                text = entity.entityType.uppercase(),
                style = MaterialTheme.typography.labelMedium,
                color = MaterialTheme.colorScheme.primary
            )
            Text(text = entity.name, style = MaterialTheme.typography.headlineSmall)
            if (entity.aliases.isNotEmpty()) {
                Text(
                    text = "aka ${entity.aliases.joinToString(", ")}",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
            Spacer(Modifier.height(12.dp))
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                entity.status?.let { AssistChip(onClick = {}, label = { Text("Status: $it") }) }
                entity.birthDate?.let { AssistChip(onClick = {}, label = { Text("Born: $it") }) }
                entity.stats.forEach { (k, v) ->
                    AssistChip(onClick = {}, label = { Text("$k: $v") })
                }
            }
            if (entity.relations.isNotEmpty()) {
                Spacer(Modifier.height(12.dp))
                Text("Key Relationships", style = MaterialTheme.typography.titleSmall)
                entity.relations.forEach { rel ->
                    Text(
                        text = "• ${rel.kind} → ${rel.target}" + (rel.span?.let { " ($it)" } ?: ""),
                        style = MaterialTheme.typography.bodyMedium
                    )
                }
            }
            Spacer(Modifier.height(12.dp))
            HorizontalDivider()
            Spacer(Modifier.height(10.dp))
            Text(
                text = entity.body.take(420),
                style = MaterialTheme.typography.bodyMedium
            )
            Spacer(Modifier.height(16.dp))
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                Button(onClick = { onOpenFull(entity) }) {
                    Text("Open Full Sheet")
                }
            }
            Spacer(Modifier.height(24.dp))
        }
    }
}
