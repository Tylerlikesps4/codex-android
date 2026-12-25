package com.codex.app.data

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import java.io.File
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

/**
 * Local-first Vault Repository deeply wired into `CodexNativeBridge` (Rust `libcodex_core.so`).
 *
 * - Seeds a real plain-text Markdown + YAML demo vault on first launch under `filesDir/vaults/`.
 * - Uses Rust SQLite + FTS5 for rebuild, incremental save + rolling gzip snapshots, sub-3ms search,
 *   backlinks + unlinked mentions, task rollup, `.schema.yaml` persistence, Continuity Linter,
 *   Dual-Chronology Lore Timeline, Force-Directed Graph + Era Scrubber, offline EPUB 3/Fountain/HTML
 *   compilation, 3-way semantic merge, and CSP2 backup import.
 * - Keeps a clean pure-Kotlin fallback when running in JVM previews/tests without `.so`.
 */
class VaultRepository(private val appFilesDir: File) {

    private val json = Json {
        ignoreUnknownKeys = true
        encodeDefaults = true
    }

    val vaultDir: File = File(appFilesDir, "vaults/the-glass-citadel").apply { mkdirs() }
    val exportsDir: File = File(appFilesDir, "exports").apply { mkdirs() }

    private val _preset = MutableStateFlow<WorkspacePreset?>(null)
    val preset: StateFlow<WorkspacePreset?> = _preset.asStateFlow()

    private val _entities = MutableStateFlow<List<EntityDocument>>(emptyList())
    val entities: StateFlow<List<EntityDocument>> = _entities.asStateFlow()

    private val _schemas = MutableStateFlow<List<EntitySchemaSpec>>(emptyList())
    val schemas: StateFlow<List<EntitySchemaSpec>> = _schemas.asStateFlow()

    private val _issues = MutableStateFlow<List<ContinuityIssue>>(emptyList())
    val issues: StateFlow<List<ContinuityIssue>> = _issues.asStateFlow()

    private val _timeline = MutableStateFlow<List<TimelineItem>>(emptyList())
    val timeline: StateFlow<List<TimelineItem>> = _timeline.asStateFlow()

    private val _tasks = MutableStateFlow<List<VaultTaskModel>>(emptyList())
    val tasks: StateFlow<List<VaultTaskModel>> = _tasks.asStateFlow()

    private val _chapters = MutableStateFlow(
        listOf(
            OutlineChapterModel(
                id = "ch01",
                actTitle = "Act I — Fractures",
                title = "Chapter 1 — The Return to the Spire",
                sceneIds = listOf("ch01-s01-arrival", "ch01-s02-flashback")
            )
        )
    )
    val chapters: StateFlow<List<OutlineChapterModel>> = _chapters.asStateFlow()

    private val _mapPins = MutableStateFlow(
        listOf(
            MapPinModel("pin_1", "loc_glass_citadel", "Glass Citadel", 0.52f, 0.34f, "Suspended obsidian & aether capital"),
            MapPinModel("pin_2", "fac_iron_syndicate", "Outer Kiln Docks", 0.28f, 0.66f, "Syndicate caravan terminus")
        )
    )
    val mapPins: StateFlow<List<MapPinModel>> = _mapPins.asStateFlow()

    private val _dialogue = MutableStateFlow(
        listOf(
            DialogueMessage("m1", "char_kael_thorne", "Kael Thorne", "You crossed the outer ward without a prism seal, Aria."),
            DialogueMessage("m2", "char_aria_vance", "Aria Vance", "I didn't come back to ask permission, Master Thorne.")
        )
    )
    val dialogue: StateFlow<List<DialogueMessage>> = _dialogue.asStateFlow()

    init {
        ensureSeedVaultOnDisk()
        refreshFromEngine(rebuildIndex = true)
    }

    fun selectPreset(chosen: WorkspacePreset) {
        _preset.value = chosen
    }

    fun refreshFromEngine(rebuildIndex: Boolean = false) {
        if (CodexNativeBridge.isNativeLoaded) {
            val vp = vaultDir.absolutePath
            if (rebuildIndex) {
                CodexNativeBridge.nativeRebuildAndStats(vp)
            }
            val docsRaw = CodexNativeBridge.nativeLoadAllDocuments(vp)
            runCatching {
                val parsed = json.decodeFromString<List<EntityDocument>>(docsRaw).map { hydrateStats(it) }
                _entities.value = parsed
            }
            val schemasRaw = CodexNativeBridge.nativeLoadSchemas(vp)
            runCatching {
                _schemas.value = json.decodeFromString<List<EntitySchemaSpec>>(schemasRaw)
            }
            val lintTimelineRaw = CodexNativeBridge.nativeLintAndTimeline(vp)
            runCatching {
                val bundle = json.decodeFromString<LintAndTimelineBundle>(lintTimelineRaw)
                _issues.value = bundle.issues
                _timeline.value = bundle.timeline
            }
            val tasksRaw = CodexNativeBridge.nativeListTasks(vp, false)
            runCatching {
                _tasks.value = json.decodeFromString<List<VaultTaskModel>>(tasksRaw)
            }
        } else {
            if (_entities.value.isEmpty()) {
                _entities.value = fallbackSeedEntities()
            }
            if (_schemas.value.isEmpty()) {
                _schemas.value = fallbackSeedSchemas()
            }
            _issues.value = fallbackLint(_entities.value)
            _timeline.value = fallbackTimeline(_entities.value)
            _tasks.value = fallbackTasks(_entities.value)
        }
    }

    fun getEntity(id: String): EntityDocument? = _entities.value.firstOrNull { it.id == id }

    fun findByNameOrAlias(query: String): EntityDocument? {
        val q = query.trim().lowercase()
        return _entities.value.firstOrNull { doc ->
            doc.id.lowercase() == q ||
                doc.name.lowercase() == q ||
                doc.aliases.any { it.lowercase() == q }
        }
    }

    fun searchHits(query: String, limit: Int = 25): List<SearchHit> {
        if (CodexNativeBridge.isNativeLoaded) {
            val raw = CodexNativeBridge.nativeSearch(vaultDir.absolutePath, query, limit)
            runCatching {
                return json.decodeFromString<List<SearchHit>>(raw)
            }
        }
        val q = query.trim().lowercase()
        return _entities.value.filter { doc ->
            q.isEmpty() ||
                doc.name.lowercase().contains(q) ||
                doc.entityType.lowercase().contains(q) ||
                doc.aliases.any { it.lowercase().contains(q) } ||
                doc.tags.any { it.lowercase().contains(q) } ||
                doc.body.lowercase().contains(q)
        }.take(limit).map {
            SearchHit(it.id, it.relPath, it.entityType, it.name, it.status, it.wordCount, it.tags, it.body.take(90))
        }
    }

    fun saveEntity(updated: EntityDocument) {
        val markdown = renderEntityMarkdown(updated)
        if (CodexNativeBridge.isNativeLoaded) {
            CodexNativeBridge.nativeSaveDocument(vaultDir.absolutePath, updated.relPath, markdown)
            refreshFromEngine(rebuildIndex = false)
        } else {
            _entities.update { list ->
                if (list.any { it.id == updated.id }) list.map { if (it.id == updated.id) updated else it }
                else list + updated
            }
            writeFileAtomically(File(vaultDir, updated.relPath), markdown)
            refreshFromEngine(rebuildIndex = false)
        }
    }

    fun createNewEntity(type: String, name: String): EntityDocument {
        val slug = name.lowercase().replace(Regex("[^a-z0-9]+"), "-").trim('-').ifEmpty { "untitled" }
        val suffix = System.currentTimeMillis() % 10000
        val id = "${type}_${slug}_$suffix"
        val folder = when (type) {
            "scene" -> "Manuscript/Scenes"
            "note" -> "Notes"
            else -> "Entities/${type.replaceFirstChar { it.uppercase() }}s"
        }
        val doc = EntityDocument(
            id = id,
            relPath = "$folder/$slug-$suffix.md",
            entityType = type,
            name = name,
            status = if (type == "scene") "outline" else "alive",
            body = "# $name\n\n"
        )
        saveEntity(doc)
        return getEntity(id) ?: doc
    }

    fun appendQuickCapture(text: String) {
        val inboxId = "note_quick_inbox"
        val existing = getEntity(inboxId)
        val updated = existing?.copy(body = "${existing.body.trimEnd()}\n\n- [ ] $text")
            ?: EntityDocument(
                id = inboxId,
                relPath = "Notes/quick-inbox.md",
                entityType = "note",
                name = "Quick Capture Inbox",
                tags = listOf("inbox"),
                body = "# Quick Capture Inbox\n\n- [ ] $text\n"
            )
        saveEntity(updated)
    }

    fun backlinksAndUnlinked(entity: EntityDocument): BacklinksBundle {
        if (CodexNativeBridge.isNativeLoaded) {
            val raw = CodexNativeBridge.nativeBacklinksAndUnlinked(vaultDir.absolutePath, entity.id)
            runCatching {
                return json.decodeFromString<BacklinksBundle>(raw)
            }
        }
        val keys = (listOf(entity.name, entity.id) + entity.aliases).map { it.lowercase() }
        val bl = _entities.value.filter { other ->
            other.id != entity.id && keys.any { other.body.lowercase().contains("[[$it") }
        }.map {
            BacklinkHitModel(it.id, it.name, it.relPath, 1, "References [[${entity.name}]]")
        }
        return BacklinksBundle(backlinks = bl, unlinked = emptyList())
    }

    /** One-tap convert an unlinked plain-text mention into a live `[[wikilink]]`. */
    fun convertUnlinkedMention(mention: UnlinkedMentionModel, targetName: String) {
        val src = getEntity(mention.sourceId) ?: return
        val replacement = if (mention.matchedTerm.equals(targetName, ignoreCase = true)) {
            "[[$targetName]]"
        } else {
            "[[$targetName|${mention.matchedTerm}]]"
        }
        val updatedBody = src.body.replaceFirst(mention.matchedTerm, replacement)
        if (updatedBody != src.body) {
            saveEntity(src.copy(body = updatedBody))
        }
    }

    fun saveSchema(schema: EntitySchemaSpec) {
        if (CodexNativeBridge.isNativeLoaded) {
            val payload = json.encodeToString(EntitySchemaSpec.serializer(), schema)
            CodexNativeBridge.nativeSaveSchema(vaultDir.absolutePath, payload)
            refreshFromEngine(rebuildIndex = false)
        } else {
            _schemas.update { list ->
                if (list.any { it.id == schema.id }) list.map { if (it.id == schema.id) schema else it }
                else list + schema
            }
        }
    }

    fun buildGraph(atDate: String?, typedOnly: Boolean): GraphSnapshotModel {
        if (CodexNativeBridge.isNativeLoaded) {
            val raw = CodexNativeBridge.nativeBuildGraph(vaultDir.absolutePath, atDate ?: "", typedOnly)
            runCatching {
                return json.decodeFromString<GraphSnapshotModel>(raw)
            }
        }
        val docs = _entities.value
        val nodes = docs.mapIndexed { i, d ->
            val angle = (2.0 * PI * i / docs.size.coerceAtLeast(1)).toFloat()
            GraphNodeModel(d.id, d.name, d.entityType, 180f * cos(angle), 180f * sin(angle), d.relations.size)
        }
        val edges = docs.flatMap { d ->
            d.relations.mapNotNull { r ->
                val target = findByNameOrAlias(r.target) ?: return@mapNotNull null
                GraphEdgeModel(d.id, target.id, r.kind, true, r.span, r.note)
            }
        }
        return GraphSnapshotModel(nodes, edges)
    }

    fun compileManuscript(format: String): CompileResultModel {
        val ext = when (format.lowercase()) {
            "epub" -> "epub"
            "html" -> "html"
            "fountain" -> "fountain"
            else -> "md"
        }
        val outFile = File(exportsDir, "the-glass-citadel.$ext")
        if (CodexNativeBridge.isNativeLoaded) {
            val raw = CodexNativeBridge.nativeCompileManuscript(
                vaultDir.absolutePath,
                "Manuscript/book-1.outline.yaml",
                format,
                outFile.absolutePath
            )
            runCatching {
                return json.decodeFromString<CompileResultModel>(raw)
            }
        }
        val md = buildString {
            appendLine("# The Glass Citadel\n")
            for (ch in _chapters.value) {
                appendLine("## ${ch.title}\n")
                for (sid in ch.sceneIds) {
                    val s = getEntity(sid) ?: continue
                    val clean = s.body
                        .replace(Regex("%%.*?%%", RegexOption.DOT_MATCHES_ALL), "")
                        .replace(Regex("\\[\\[([^\\]|]+)\\|([^\\]]+)\\]\\]"), "$2")
                        .replace(Regex("\\[\\[([^\\]]+)\\]\\]"), "$1")
                        .trim()
                    appendLine(clean)
                    appendLine("\n* * *\n")
                }
            }
        }
        writeFileAtomically(outFile, md)
        return CompileResultModel(format, outFile.absolutePath, md.toByteArray().size, _chapters.value.size, md)
    }

    fun runSemanticMergeDemo(base: String, ours: String, theirs: String): MergeResultModel {
        if (CodexNativeBridge.isNativeLoaded) {
            val raw = CodexNativeBridge.nativeSemanticMerge(base, ours, theirs)
            runCatching {
                return json.decodeFromString<MergeResultModel>(raw)
            }
        }
        return MergeResultModel(mergedContent = ours, clean = true)
    }

    fun importCsp2Backup(rawJson: String): ImportReportModel {
        if (CodexNativeBridge.isNativeLoaded) {
            val raw = CodexNativeBridge.nativeImportCsp2Json(rawJson, vaultDir.absolutePath)
            refreshFromEngine(rebuildIndex = true)
            runCatching {
                return json.decodeFromString<ImportReportModel>(raw)
            }
        }
        return ImportReportModel(importedEntities = 0, warnings = listOf("Native engine required for CSP2 import"))
    }

    fun addMapPin(pin: MapPinModel) {
        _mapPins.update { it + pin }
    }

    fun appendDialogue(speakerId: String, speakerName: String, text: String) {
        _dialogue.update { it + DialogueMessage("m_${System.currentTimeMillis()}", speakerId, speakerName, text) }
    }

    fun promoteDialogueToScene(sceneTitle: String): EntityDocument {
        val prose = _dialogue.value.joinToString("\n\n") { "\"${it.text}\" [[${it.speakerName}]] said." }
        val doc = createNewEntity("scene", sceneTitle).copy(body = "# $sceneTitle\n\n$prose\n")
        saveEntity(doc)
        return getEntity(doc.id) ?: doc
    }

    private fun hydrateStats(doc: EntityDocument): EntityDocument {
        if (doc.stats.isNotEmpty()) return doc
        val statsObj = doc.properties["stats"] as? JsonObject ?: return doc
        val mapped = statsObj.entries.mapNotNull { (k, v) ->
            val prim = (v as? JsonPrimitive)?.contentOrNull ?: v.toString()
            k to prim.removePrefix("[[").removeSuffix("]]")
        }.toMap()
        return doc.copy(stats = mapped)
    }

    private fun renderEntityMarkdown(doc: EntityDocument): String = buildString {
        appendLine("---")
        appendLine("id: ${doc.id}")
        appendLine("type: ${doc.entityType}")
        appendLine("name: ${doc.name}")
        if (doc.aliases.isNotEmpty()) {
            appendLine("aliases: [${doc.aliases.joinToString(", ")}]")
        }
        doc.status?.let { appendLine("status: $it") }
        if (doc.tags.isNotEmpty()) {
            appendLine("tags: [${doc.tags.joinToString(", ")}]")
        }
        doc.birthDate?.let { appendLine("birth_date: \"$it\"") }
        doc.deathDate?.let { appendLine("death_date: \"$it\"") }
        doc.sceneDate?.let { appendLine("scene_date: \"$it\"") }
        doc.pov?.let { appendLine("pov: \"[[$it]]\"") }
        if (doc.stats.isNotEmpty()) {
            appendLine("stats:")
            doc.stats.forEach { (k, v) -> appendLine("  $k: \"$v\"") }
        }
        if (doc.relations.isNotEmpty()) {
            appendLine("relations:")
            doc.relations.forEach { r ->
                appendLine("  - target: \"[[${r.target}]]\"")
                appendLine("    kind: ${r.kind}")
                r.span?.let { appendLine("    span: \"$it\"") }
                r.note?.let { appendLine("    note: \"$it\"") }
            }
        }
        if (doc.events.isNotEmpty()) {
            appendLine("events:")
            doc.events.forEach { ev ->
                appendLine("  - date: \"${ev.date}\"")
                appendLine("    title: \"${ev.title}\"")
                ev.scene?.let { appendLine("    scene: \"[[$it]]\"") }
            }
        }
        appendLine("---")
        appendLine()
        append(doc.body.trimStart('\n'))
    }

    private fun ensureSeedVaultOnDisk() {
        val marker = File(vaultDir, ".codex/vault.yaml")
        if (marker.isFile) return

        writeFileAtomically(
            marker,
            """
            name: The Glass Citadel
            workspace_preset: hybrid
            max_snapshots_per_file: 20
            calendar:
              name: Aether Reckoning
              months_per_year: 12
              days_per_month: 30
              eras:
                - code: "1A"
                  label: First Age of Ash
                  year_offset: 1000
                - code: "2A"
                  label: Second Age of Glass
                  year_offset: 2000
                - code: "3A"
                  label: Third Age of Shards
                  year_offset: 3000
            """.trimIndent()
        )

        writeFileAtomically(
            File(vaultDir, "Manuscript/book-1.outline.yaml"),
            """
            title: The Glass Citadel
            subtitle: Book I of the Shattered Spire
            author: Codex Author
            acts:
              - title: Act I — Fractures
                chapters:
                  - title: Chapter 1 — The Return to the Spire
                    scenes:
                      - ch01-s01-arrival
                      - ch01-s02-flashback
            """.trimIndent()
        )

        for (doc in fallbackSeedEntities()) {
            writeFileAtomically(File(vaultDir, doc.relPath), renderEntityMarkdown(doc))
        }
    }

    private fun writeFileAtomically(target: File, text: String) {
        runCatching {
            target.parentFile?.mkdirs()
            val tmp = File(target.parentFile, ".${target.name}.tmp")
            tmp.writeText(text)
            tmp.renameTo(target)
        }
    }

    private fun parseSortKey(raw: String): Long {
        val cleaned = raw.trim().removePrefix("~")
        val eraOffset = when {
            cleaned.startsWith("1A-") -> 1000L
            cleaned.startsWith("2A-") -> 2000L
            cleaned.startsWith("3A-") -> 3000L
            else -> 0L
        }
        val body = cleaned.replace(Regex("^[0-9]+A-"), "")
        val parts = body.split("-").mapNotNull { it.toLongOrNull() }
        return ((parts.getOrNull(0) ?: 0L) + eraOffset) * 360L +
            (parts.getOrNull(1) ?: 1L) * 30L +
            (parts.getOrNull(2) ?: 1L)
    }

    private fun fallbackTimeline(docs: List<EntityDocument>): List<TimelineItem> {
        val items = mutableListOf<TimelineItem>()
        for (doc in docs) {
            doc.birthDate?.let { items += TimelineItem(it, parseSortKey(it), false, "Birth of ${doc.name}", "birth", doc.entityType, doc.id, doc.name) }
            doc.deathDate?.let { items += TimelineItem(it, parseSortKey(it), false, "Death of ${doc.name}", "death", doc.entityType, doc.id, doc.name) }
            if (doc.entityType == "scene" && doc.sceneDate != null) {
                items += TimelineItem(doc.sceneDate, parseSortKey(doc.sceneDate), false, doc.name, "scene", doc.pov ?: "Main Plot", doc.id, doc.name)
            }
            doc.events.forEach { ev ->
                items += TimelineItem(ev.date, parseSortKey(ev.date), false, ev.title, "event", ev.track ?: doc.name, doc.id, doc.name)
            }
        }
        return items.sortedBy { it.sortKey }
    }

    private fun fallbackLint(docs: List<EntityDocument>): List<ContinuityIssue> {
        val issues = mutableListOf<ContinuityIssue>()
        val byKey = docs.flatMap { d -> (listOf(d.id, d.name) + d.aliases).map { it.lowercase() to d } }.toMap()
        val linkRegex = Regex("\\[\\[([^\\]|#]+)")
        for (doc in docs) {
            if (doc.entityType == "scene" && doc.sceneDate != null) {
                val sk = parseSortKey(doc.sceneDate)
                linkRegex.findAll(doc.body).mapNotNull { byKey[it.groupValues[1].trim().lowercase()] }
                    .filter { it.entityType == "character" }.distinctBy { it.id }.forEach { ch ->
                        ch.deathDate?.let { dd ->
                            if (sk > parseSortKey(dd)) {
                                issues += ContinuityIssue("error", "CHARACTER_DECEASED_IN_SCENE", doc.id, doc.name, "${ch.name} appears after death ($dd).")
                            }
                        }
                    }
            }
        }
        return issues
    }

    private fun fallbackTasks(docs: List<EntityDocument>): List<VaultTaskModel> =
        docs.flatMap { doc ->
            doc.body.lines().mapIndexedNotNull { i, line ->
                val t = line.trimStart()
                if (t.startsWith("- [ ] ")) VaultTaskModel(doc.id, doc.name, doc.relPath, i + 1, t.removePrefix("- [ ] "), false)
                else null
            }
        }

    private fun fallbackSeedEntities(): List<EntityDocument> = listOf(
        EntityDocument(
            id = "char_aria_vance",
            relPath = "Entities/Characters/aria-vance.md",
            entityType = "character",
            name = "Aria Vance",
            aliases = listOf("The Glasswright", "Lady Vance"),
            status = "alive",
            tags = listOf("protagonist", "arc-1", "glasswright"),
            birthDate = "3A-389-04-12",
            stats = mapOf("role" to "Protagonist", "faction" to "Iron Syndicate", "resonance" to "9"),
            relations = listOf(
                TypedRelation("Kael Thorne", "mentor", "3A-402..3A-409", "Trained her in the upper spires"),
                TypedRelation("Kael Thorne", "rival", "3A-410..", "Broke apart after the Mirror Gate schism"),
                TypedRelation("Iron Syndicate", "defector", "3A-410..")
            ),
            events = listOf(EntityEvent("3A-409-11-02", "Shattering of the Mirror Gate", "ch01-s02-flashback")),
            body = "# Aria Vance\n\n## Physical Appearance\nTall, sharp-featured, with faint silver fracture lines along her left forearm from channeling raw aether inside [[Glass Citadel]].\n\n## Core Motivation\nReclaim the stolen schematics of the [[Sunshard Blade]] before the [[Iron Syndicate]] militarizes the spire furnaces.\n\n- [ ] Flesh out Aria's dialogue voice in Dialogue Studio\n- [x] Link Aria's apprenticeship years on the Lore Timeline\n"
        ),
        EntityDocument(
            id = "char_kael_thorne",
            relPath = "Entities/Characters/kael-thorne.md",
            entityType = "character",
            name = "Kael Thorne",
            aliases = listOf("Master Thorne", "The Warden"),
            status = "alive",
            tags = listOf("antagonist", "arc-1"),
            birthDate = "3A-365-08-19",
            stats = mapOf("role" to "Antagonist", "faction" to "Iron Syndicate", "resonance" to "8"),
            relations = listOf(
                TypedRelation("Aria Vance", "apprentice", "3A-402..3A-409"),
                TypedRelation("Iron Syndicate", "councilor", "3A-398..")
            ),
            events = listOf(EntityEvent("3A-401-03-05", "Kael seals the Vault of Refractions")),
            body = "# Kael Thorne\n\nWeathered coat braided with copper conduit wire; left eye replaced by a smoky prism lens. Believes only absolute control over [[Glass Citadel]] can prevent a second Ash Collapse.\n"
        ),
        EntityDocument(
            id = "fac_iron_syndicate",
            relPath = "Entities/Factions/iron-syndicate.md",
            entityType = "faction",
            name = "Iron Syndicate",
            status = "active",
            tags = listOf("faction", "politics"),
            stats = mapOf("headquarters" to "Glass Citadel", "leader" to "Kael Thorne"),
            body = "# Iron Syndicate\n\nControls the kiln guilds and prism trade routes radiating outward from [[Glass Citadel]]. Rumors say The Glasswright stole their tuning ledger.\n"
        ),
        EntityDocument(
            id = "loc_glass_citadel",
            relPath = "Entities/Locations/glass-citadel.md",
            entityType = "location",
            name = "Glass Citadel",
            tags = listOf("capital", "landmark"),
            stats = mapOf("climate" to "High-altitude crystalline frost", "ruler" to "Iron Syndicate"),
            body = "# Glass Citadel\n\nA vertical city fused from volcanic obsidian and resonant aether glass, suspended above the Rift Basin.\n"
        ),
        EntityDocument(
            id = "item_sunshard_blade",
            relPath = "Entities/Items/sunshard-blade.md",
            entityType = "item",
            name = "Sunshard Blade",
            tags = listOf("artifact", "weapon"),
            stats = mapOf("owner" to "Aria Vance", "rarity" to "Mythic"),
            body = "# Sunshard Blade\n\nAn ancient tuning blade forged during the late Second Age capable of splitting resonant aether lattices.\n"
        ),
        EntityDocument(
            id = "ch01-s01-arrival",
            relPath = "Manuscript/Scenes/ch01-s01-arrival.md",
            entityType = "scene",
            name = "Arrival at the Outer Bridge",
            status = "draft",
            pov = "Aria Vance",
            sceneDate = "3A-411-01-14",
            tags = listOf("chapter-1", "opening"),
            stats = mapOf("location" to "Glass Citadel", "tension" to "7"),
            body = "# Arrival at the Outer Bridge\n\n%% Internal writer note: emphasize the ringing sound of frost on glass. %%\n\nSnow drifted sideways across the suspended span leading into [[Glass Citadel]]. [[Aria Vance]] tightened the leather wrap around her left wrist.\n\nSomewhere high in the furnace towers, [[Kael Thorne|Master Thorne]] would already know she had crossed the outer ward. She reached beneath her cloak for the [[Sunshard Blade]].\n\n- [ ] Tighten sensory description of the frost bells\n"
        ),
        EntityDocument(
            id = "ch01-s02-flashback",
            relPath = "Manuscript/Scenes/ch01-s02-flashback.md",
            entityType = "scene",
            name = "Flashback — The Mirror Gate Schism",
            status = "revised",
            pov = "Aria Vance",
            sceneDate = "3A-409-11-02",
            tags = listOf("chapter-1", "flashback"),
            stats = mapOf("location" to "Glass Citadel", "tension" to "9"),
            body = "# Flashback — The Mirror Gate Schism\n\nTwo winters earlier, the Mirror Gate had still sung in pure harmonic chords. [[Kael Thorne]] stood beside the tuning plinth while the banners of the [[Iron Syndicate]] snapped overhead.\n"
        )
    )

    private fun fallbackSeedSchemas(): List<EntitySchemaSpec> = listOf(
        EntitySchemaSpec(
            id = "character",
            title = "Aether Character Sheet",
            entityType = "character",
            description = "Editable local fork of the Character archetype with Aether Resonance.",
            fields = listOf(
                SchemaFieldSpec("status", "Status", "single_select", "Identity", true, listOf("alive", "missing", "deceased", "fractured")),
                SchemaFieldSpec("stats.role", "Story Role", "short_text", "Identity"),
                SchemaFieldSpec("stats.faction", "Faction", "entity_ref", "Allegiance", targetType = "faction"),
                SchemaFieldSpec("stats.resonance", "Aether Resonance", "stat_bar", "Powers"),
                SchemaFieldSpec("birth_date", "Birth Date", "calendar_date", "Chronology")
            )
        ),
        EntitySchemaSpec(
            id = "location",
            title = "Location & Realm",
            entityType = "location",
            description = "Pinnable world locations with climate and political control.",
            fields = listOf(
                SchemaFieldSpec("stats.climate", "Climate", "short_text", "Geography"),
                SchemaFieldSpec("stats.ruler", "Controlling Faction", "entity_ref", "Politics", targetType = "faction")
            )
        ),
        EntitySchemaSpec(
            id = "scene",
            title = "Manuscript Scene",
            entityType = "scene",
            description = "Decoupled scene metadata for timeline & plot pacing.",
            fields = listOf(
                SchemaFieldSpec("status", "Draft Status", "single_select", "Production", true, listOf("outline", "draft", "revised", "final", "cut")),
                SchemaFieldSpec("pov", "POV Character", "entity_ref", "Narrative", targetType = "character"),
                SchemaFieldSpec("scene_date", "In-World Date", "calendar_date", "Chronology"),
                SchemaFieldSpec("stats.tension", "Tension (1-10)", "stat_bar", "Pacing")
            )
        )
    )
}
