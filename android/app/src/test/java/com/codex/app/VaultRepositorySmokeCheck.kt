package com.codex.app

import com.codex.app.data.VaultRepository
import java.io.File

/**
 * Lightweight JVM verification harness for VaultRepository core workflows.
 */
object VaultRepositorySmokeCheck {
    fun run(tempDir: File): Boolean {
        val repo = VaultRepository(tempDir)
        check(repo.entities.value.size >= 7) { "Expected demo entities" }
        check(repo.issues.value.isEmpty()) { "Expected clean demo continuity" }
        check(repo.timeline.value.size >= 6) { "Expected sorted lore timeline" }
        val compiled = repo.compileManuscript("markdown")
        check(compiled.preview.contains("Master Thorne")) { "Expected flattened wikilink alias" }
        val scene = repo.promoteDialogueToScene("Confrontation")
        check(scene.entityType == "scene") { "Expected promoted scene" }
        return true
    }
}
