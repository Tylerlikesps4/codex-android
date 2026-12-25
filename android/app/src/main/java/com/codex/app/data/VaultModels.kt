package com.codex.app.data

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement

enum class WorkspacePreset(val title: String, val subtitle: String) {
    NOVEL("Novel & Fiction", "Chapters, scenes, character sheets, dual timelines, and EPUB compiler"),
    WORLDBUILDING("Worldbuilder & Lore", "Factions, maps, custom calendars, species, deities, and relationship webs"),
    TTRPG("Tabletop RPG GM", "Campaign wiki, NPC sheets, session logs, items, and interactive map pins"),
    PKM("Personal Knowledge", "Fast Obsidian-compatible Markdown notes, wikilinks, tasks, and graph"),
    HYBRID("Complete Hybrid", "All Knowledge Graph + Worldbuilding + Story Studio pillars enabled")
}

@Serializable
data class TypedRelation(
    val target: String,
    val kind: String,
    val span: String? = null,
    val note: String? = null
)

@Serializable
data class EntityEvent(
    val date: String,
    val title: String,
    val scene: String? = null,
    val track: String? = null
)

@Serializable
data class EntityDocument(
    val id: String,
    @SerialName("rel_path") val relPath: String,
    @SerialName("entity_type") val entityType: String,
    val name: String,
    val aliases: List<String> = emptyList(),
    val status: String? = null,
    val tags: List<String> = emptyList(),
    @SerialName("birth_date") val birthDate: String? = null,
    @SerialName("death_date") val deathDate: String? = null,
    @SerialName("scene_date") val sceneDate: String? = null,
    val pov: String? = null,
    val stats: Map<String, String> = emptyMap(),
    val relations: List<TypedRelation> = emptyList(),
    val events: List<EntityEvent> = emptyList(),
    val properties: Map<String, JsonElement> = emptyMap(),
    @SerialName("word_count") val indexedWordCount: Int = 0,
    val body: String = ""
) {
    val wordCount: Int
        get() = if (indexedWordCount > 0) indexedWordCount
        else body.trim().split(Regex("\\s+")).count { it.isNotBlank() }
}

@Serializable
data class SearchHit(
    val id: String,
    @SerialName("rel_path") val relPath: String,
    @SerialName("entity_type") val entityType: String,
    val name: String,
    val status: String? = null,
    @SerialName("word_count") val wordCount: Int = 0,
    val tags: List<String> = emptyList(),
    val snippet: String? = null
)

@Serializable
data class BacklinkHitModel(
    @SerialName("source_id") val sourceId: String,
    @SerialName("source_name") val sourceName: String,
    @SerialName("source_path") val sourcePath: String,
    val line: Int = 0,
    val context: String = ""
)

@Serializable
data class UnlinkedMentionModel(
    @SerialName("source_id") val sourceId: String,
    @SerialName("source_name") val sourceName: String,
    @SerialName("source_path") val sourcePath: String,
    @SerialName("matched_term") val matchedTerm: String,
    val line: Int = 0,
    val context: String = ""
)

@Serializable
data class BacklinksBundle(
    val backlinks: List<BacklinkHitModel> = emptyList(),
    val unlinked: List<UnlinkedMentionModel> = emptyList()
)

@Serializable
data class VaultTaskModel(
    @SerialName("entity_id") val entityId: String,
    @SerialName("entity_name") val entityName: String,
    @SerialName("rel_path") val relPath: String,
    val line: Int = 0,
    val text: String,
    val done: Boolean = false
)

@Serializable
data class SchemaFieldSpec(
    val key: String,
    val label: String,
    val kind: String,
    val section: String = "General",
    val required: Boolean = false,
    val options: List<String> = emptyList(),
    @SerialName("target_type") val targetType: String? = null
)

@Serializable
data class EntitySchemaSpec(
    val id: String,
    val title: String,
    @SerialName("entity_type") val entityType: String,
    val icon: String = "description",
    @SerialName("accent_hex") val accentHex: String = "#6750A4",
    val description: String = "",
    val fields: List<SchemaFieldSpec> = emptyList(),
    @SerialName("default_sections") val defaultSections: List<String> = emptyList()
)

@Serializable
data class ContinuityIssue(
    val severity: String,
    val code: String,
    @SerialName("entity_id") val entityId: String,
    @SerialName("entity_name") val entityName: String,
    val message: String
)

@Serializable
data class TimelineItem(
    @SerialName("raw_date") val rawDate: String,
    @SerialName("sort_key") val sortKey: Long,
    val fuzzy: Boolean = false,
    val title: String,
    val kind: String,
    val track: String,
    @SerialName("entity_id") val entityId: String,
    @SerialName("entity_name") val entityName: String
)

@Serializable
data class LintAndTimelineBundle(
    val issues: List<ContinuityIssue> = emptyList(),
    val timeline: List<TimelineItem> = emptyList()
)

@Serializable
data class GraphNodeModel(
    val id: String,
    val label: String,
    @SerialName("entity_type") val entityType: String,
    val x: Float,
    val y: Float,
    val degree: Int
)

@Serializable
data class GraphEdgeModel(
    val source: String,
    val target: String,
    val kind: String,
    val typed: Boolean,
    val span: String? = null,
    val note: String? = null
)

@Serializable
data class GraphSnapshotModel(
    val nodes: List<GraphNodeModel> = emptyList(),
    val edges: List<GraphEdgeModel> = emptyList()
)

@Serializable
data class CompileResultModel(
    val format: String,
    @SerialName("output_path") val outputPath: String,
    val bytes: Int,
    val chapters: Int,
    val preview: String
)

@Serializable
data class MergeConflictModel(
    val scope: String,
    @SerialName("key_or_paragraph") val keyOrParagraph: String,
    val ours: String,
    val theirs: String
)

@Serializable
data class MergeResultModel(
    @SerialName("merged_content") val mergedContent: String,
    val clean: Boolean,
    val conflicts: List<MergeConflictModel> = emptyList()
)

@Serializable
data class ImportReportModel(
    @SerialName("imported_entities") val importedEntities: Int = 0,
    @SerialName("skipped_corrupted") val skippedCorrupted: Int = 0,
    val warnings: List<String> = emptyList()
)

@Serializable
data class MapPinModel(
    val id: String,
    val locationId: String,
    val label: String,
    val xFraction: Float,
    val yFraction: Float,
    val note: String = ""
)

data class DialogueMessage(
    val id: String,
    val speakerId: String,
    val speakerName: String,
    val text: String
)

data class OutlineChapterModel(
    val id: String,
    val actTitle: String,
    val title: String,
    val sceneIds: List<String>
)
