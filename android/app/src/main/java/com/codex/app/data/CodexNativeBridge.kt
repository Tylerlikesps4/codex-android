package com.codex.app.data

/**
 * Direct JNI bridge into `libcodex_core.so` (Rust).
 * Every method returns a JSON string (either the typed payload or `{"error":"..."}`).
 * Gracefully detects when the native `.so` is absent (Compose Preview / JVM tests).
 */
object CodexNativeBridge {
    val isNativeLoaded: Boolean = try {
        System.loadLibrary("codex_core")
        true
    } catch (_: UnsatisfiedLinkError) {
        false
    }

    external fun nativeRebuildAndStats(vaultPath: String): String
    external fun nativeLoadAllDocuments(vaultPath: String): String
    external fun nativeSaveDocument(vaultPath: String, relPath: String, content: String): String
    external fun nativePatchProperty(vaultPath: String, relPath: String, key: String, valueJson: String): String
    external fun nativeSearch(vaultPath: String, query: String, limit: Int): String
    external fun nativeBacklinksAndUnlinked(vaultPath: String, entityId: String): String
    external fun nativeListTasks(vaultPath: String, includeDone: Boolean): String
    external fun nativeLoadSchemas(vaultPath: String): String
    external fun nativeSaveSchema(vaultPath: String, schemaJson: String): String
    external fun nativeLintAndTimeline(vaultPath: String): String
    external fun nativeBuildGraph(vaultPath: String, atDate: String, typedOnly: Boolean): String
    external fun nativeCompileManuscript(
        vaultPath: String,
        outlineRelPath: String,
        format: String,
        outputPath: String
    ): String
    external fun nativeSemanticMerge(base: String, ours: String, theirs: String): String
    external fun nativeImportCsp2Json(rawJson: String, vaultPath: String): String
}
