package com.codex.app.ui.screens

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Button
import androidx.compose.material3.LinearProgressIndicator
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
import com.codex.app.data.EntityDocument

/**
 * Distraction-free mobile Manuscript Writer with live word-count goal bar and
 * interactive Lore Peek chips for every [[Entity]] mentioned in the scene.
 */
@Composable
fun ManuscriptWriterScreen(
    scene: EntityDocument,
    onSave: (EntityDocument) -> Unit,
    onPeekEntityByName: (String) -> Unit,
    onBack: () -> Unit
) {
    var draft by remember(scene.id) { mutableStateOf(scene.body) }
    val wordCount = remember(draft) { draft.trim().split(Regex("\\s+")).count { it.isNotBlank() } }
    val sessionGoal = 500
    val mentionedNames = remember(draft) {
        Regex("\\[\\[([^\\]|#]+)")
            .findAll(draft)
            .map { it.groupValues[1].trim() }
            .distinct()
            .toList()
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
            TextButton(onClick = {
                onSave(scene.copy(body = draft))
                onBack()
            }) { Text("← Outline") }

            Button(onClick = { onSave(scene.copy(body = draft)) }) {
                Text("Save Draft")
            }
        }

        Text(scene.name, style = MaterialTheme.typography.titleLarge)
        Text(
            "POV: ${scene.pov ?: "—"} • Date: ${scene.sceneDate ?: "—"} • $wordCount / $sessionGoal words",
            style = MaterialTheme.typography.labelMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
        Spacer(Modifier.height(6.dp))
        LinearProgressIndicator(
            progress = { (wordCount.toFloat() / sessionGoal).coerceIn(0f, 1f) },
            modifier = Modifier.fillMaxWidth()
        )

        if (mentionedNames.isNotEmpty()) {
            Spacer(Modifier.height(10.dp))
            Text("Lore Peek (Tap without leaving scene):", style = MaterialTheme.typography.labelSmall)
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                mentionedNames.forEach { target ->
                    AssistChip(
                        onClick = { onPeekEntityByName(target) },
                        label = { Text("[[$target]]") }
                    )
                }
            }
        }

        Spacer(Modifier.height(10.dp))

        OutlinedTextField(
            value = draft,
            onValueChange = { draft = it },
            placeholder = { Text("Write your scene here… Use [[Character]] to link lore live.") },
            modifier = Modifier
                .fillMaxWidth()
                .weight(1f)
        )
    }
}
