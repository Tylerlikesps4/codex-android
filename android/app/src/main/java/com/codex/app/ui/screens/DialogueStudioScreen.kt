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
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.Button
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ElevatedCard
import androidx.compose.material3.FilterChip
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
import com.codex.app.data.DialogueMessage
import com.codex.app.data.EntityDocument

/**
 * Character Dialogue & Roleplay Studio (restoring & upgrading CSP1's most-missed feature):
 * Switch character speakers with one tap to improvise natural dialogue, then promote straight
 * into a Manuscript Scene.
 */
@Composable
fun DialogueStudioScreen(
    characters: List<EntityDocument>,
    messages: List<DialogueMessage>,
    onSend: (speakerId: String, speakerName: String, text: String) -> Unit,
    onPromoteToScene: () -> Unit,
    onBack: () -> Unit
) {
    var activeSpeaker by remember(characters) { mutableStateOf(characters.firstOrNull()) }
    var draftLine by remember { mutableStateOf("") }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(16.dp)
    ) {
        Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
            TextButton(onClick = onBack) { Text("← Back") }
            Button(onClick = onPromoteToScene) { Text("Promote to Scene") }
        }
        Text("Character Dialogue Studio", style = MaterialTheme.typography.headlineSmall)
        Spacer(Modifier.height(8.dp))

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            characters.forEach { ch ->
                FilterChip(
                    selected = activeSpeaker?.id == ch.id,
                    onClick = { activeSpeaker = ch },
                    label = { Text(ch.name) }
                )
            }
        }

        Spacer(Modifier.height(10.dp))

        LazyColumn(
            modifier = Modifier.weight(1f),
            verticalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            items(messages, key = { it.id }) { msg ->
                val isFirst = msg.speakerId == characters.firstOrNull()?.id
                ElevatedCard(
                    colors = CardDefaults.elevatedCardColors(
                        containerColor = if (isFirst) {
                            MaterialTheme.colorScheme.primaryContainer
                        } else {
                            MaterialTheme.colorScheme.surfaceVariant
                        }
                    ),
                    modifier = Modifier.fillMaxWidth()
                ) {
                    Column(modifier = Modifier.padding(12.dp)) {
                        Text(msg.speakerName, style = MaterialTheme.typography.labelMedium)
                        Spacer(Modifier.height(2.dp))
                        Text(msg.text, style = MaterialTheme.typography.bodyMedium)
                    }
                }
            }
        }

        Spacer(Modifier.height(8.dp))
        Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            OutlinedTextField(
                value = draftLine,
                onValueChange = { draftLine = it },
                placeholder = { Text("Speak as ${activeSpeaker?.name ?: "Character"}…") },
                modifier = Modifier.weight(1f)
            )
            Button(
                enabled = draftLine.isNotBlank() && activeSpeaker != null,
                onClick = {
                    activeSpeaker?.let { sp ->
                        onSend(sp.id, sp.name, draftLine.trim())
                        draftLine = ""
                    }
                }
            ) {
                Text("Send")
            }
        }
    }
}
