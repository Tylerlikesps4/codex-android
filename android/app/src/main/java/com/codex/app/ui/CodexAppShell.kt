package com.codex.app.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.AutoStories
import androidx.compose.material.icons.filled.Home
import androidx.compose.material.icons.filled.Hub
import androidx.compose.material.icons.filled.Public
import androidx.compose.material.icons.filled.Search
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationRail
import androidx.compose.material3.NavigationRailItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.windowsizeclass.WindowSizeClass
import androidx.compose.material3.windowsizeclass.WindowWidthSizeClass
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import com.codex.app.data.EntityDocument
import com.codex.app.data.VaultRepository
import com.codex.app.ui.components.LorePeekSheet
import com.codex.app.ui.components.QuickSwitcherDialog
import com.codex.app.ui.screens.DialogueStudioScreen
import com.codex.app.ui.screens.EntityEditorScreen
import com.codex.app.ui.screens.GraphAndMapScreen
import com.codex.app.ui.screens.HomeScreen
import com.codex.app.ui.screens.ManuscriptWriterScreen
import com.codex.app.ui.screens.OnboardingScreen
import com.codex.app.ui.screens.StoryStudioScreen
import com.codex.app.ui.screens.TemplateBuilderScreen
import com.codex.app.ui.screens.WorldExplorerScreen
import com.codex.app.ui.theme.CodexThemeMode

private enum class TopDestination(val label: String, val icon: ImageVector) {
    HOME("Home", Icons.Default.Home),
    WORLD("World", Icons.Default.Public),
    STORY("Story", Icons.Default.AutoStories),
    GRAPH("Graph", Icons.Default.Hub)
}

private sealed interface OverlayRoute {
    data class EditEntity(val entityId: String) : OverlayRoute
    data class WriteScene(val sceneId: String) : OverlayRoute
    data object DialogueStudio : OverlayRoute
    data object TemplateBuilder : OverlayRoute
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun CodexAppShell(
    repository: VaultRepository,
    windowSizeClass: WindowSizeClass,
    themeMode: CodexThemeMode,
    onThemeModeChange: (CodexThemeMode) -> Unit
) {
    val preset by repository.preset.collectAsState()
    val entities by repository.entities.collectAsState()
    val schemas by repository.schemas.collectAsState()
    val issues by repository.issues.collectAsState()
    val timeline by repository.timeline.collectAsState()
    val tasks by repository.tasks.collectAsState()
    val chapters by repository.chapters.collectAsState()
    val mapPins by repository.mapPins.collectAsState()
    val dialogue by repository.dialogue.collectAsState()

    if (preset == null) {
        OnboardingScreen(onSelectPreset = repository::selectPreset)
        return
    }

    var currentTab by remember { mutableStateOf(TopDestination.HOME) }
    var overlay by remember { mutableStateOf<OverlayRoute?>(null) }
    var showQuickSwitcher by remember { mutableStateOf(false) }
    var peekEntity by remember { mutableStateOf<EntityDocument?>(null) }

    val isExpanded = windowSizeClass.widthSizeClass != WindowWidthSizeClass.Compact

    fun openEntity(doc: EntityDocument) {
        overlay = if (doc.entityType == "scene") {
            OverlayRoute.WriteScene(doc.id)
        } else {
            OverlayRoute.EditEntity(doc.id)
        }
    }

    fun openEntityById(id: String) {
        entities.firstOrNull { it.id == id }?.let(::openEntity)
    }

    Scaffold(
        topBar = {
            if (overlay == null) {
                TopAppBar(
                    title = { Text("Codex • ${currentTab.label}") },
                    actions = {
                        IconButton(onClick = { showQuickSwitcher = true }) {
                            Icon(Icons.Default.Search, contentDescription = "Quick Switcher")
                        }
                    }
                )
            }
        },
        bottomBar = {
            if (!isExpanded && overlay == null) {
                NavigationBar {
                    TopDestination.entries.forEach { dest ->
                        NavigationBarItem(
                            selected = currentTab == dest,
                            onClick = { currentTab = dest },
                            icon = { Icon(dest.icon, contentDescription = dest.label) },
                            label = { Text(dest.label) }
                        )
                    }
                }
            }
        },
        floatingActionButton = {
            if (overlay == null) {
                FloatingActionButton(
                    onClick = {
                        val created = repository.createNewEntity(
                            type = if (currentTab == TopDestination.STORY) "scene" else "character",
                            name = if (currentTab == TopDestination.STORY) "Untitled Scene" else "New Character"
                        )
                        openEntity(created)
                    }
                ) {
                    Icon(Icons.Default.Add, contentDescription = "Create Entity")
                }
            }
        }
    ) { innerPadding ->
        Row(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding)
        ) {
            if (isExpanded && overlay == null) {
                NavigationRail {
                    TopDestination.entries.forEach { dest ->
                        NavigationRailItem(
                            selected = currentTab == dest,
                            onClick = { currentTab = dest },
                            icon = { Icon(dest.icon, contentDescription = dest.label) },
                            label = { Text(dest.label) }
                        )
                    }
                }
            }

            Box(modifier = Modifier.weight(1f)) {
                when (val route = overlay) {
                    is OverlayRoute.EditEntity -> {
                        val doc = entities.firstOrNull { it.id == route.entityId }
                        if (doc != null) {
                            val linksBundle = remember(doc, entities) {
                                repository.backlinksAndUnlinked(doc)
                            }
                            EntityEditorScreen(
                                entity = doc,
                                linksBundle = linksBundle,
                                onSave = repository::saveEntity,
                                onPeekEntityByName = { name ->
                                    peekEntity = repository.findByNameOrAlias(name)
                                },
                                onOpenEntityById = ::openEntityById,
                                onConvertUnlinkedMention = { mention ->
                                    repository.convertUnlinkedMention(mention, doc.name)
                                },
                                onBack = { overlay = null }
                            )
                        } else {
                            overlay = null
                        }
                    }

                    is OverlayRoute.WriteScene -> {
                        val scene = entities.firstOrNull { it.id == route.sceneId }
                        if (scene != null) {
                            ManuscriptWriterScreen(
                                scene = scene,
                                onSave = repository::saveEntity,
                                onPeekEntityByName = { name ->
                                    peekEntity = repository.findByNameOrAlias(name)
                                },
                                onBack = { overlay = null }
                            )
                        } else {
                            overlay = null
                        }
                    }

                    OverlayRoute.DialogueStudio -> {
                        DialogueStudioScreen(
                            characters = entities.filter { it.entityType == "character" },
                            messages = dialogue,
                            onSend = repository::appendDialogue,
                            onPromoteToScene = {
                                val scene = repository.promoteDialogueToScene("Dialogue Scene")
                                overlay = OverlayRoute.WriteScene(scene.id)
                            },
                            onBack = { overlay = null }
                        )
                    }

                    OverlayRoute.TemplateBuilder -> {
                        TemplateBuilderScreen(
                            schemas = schemas,
                            onSaveSchema = repository::saveSchema,
                            onBack = { overlay = null }
                        )
                    }

                    null -> {
                        when (currentTab) {
                            TopDestination.HOME -> HomeScreen(
                                entities = entities,
                                issues = issues,
                                tasks = tasks,
                                themeMode = themeMode,
                                onThemeModeChange = onThemeModeChange,
                                onQuickCapture = repository::appendQuickCapture,
                                onOpenEntity = ::openEntity,
                                onOpenEntityById = ::openEntityById,
                                onOpenDialogueStudio = { overlay = OverlayRoute.DialogueStudio },
                                onOpenTemplateBuilder = { overlay = OverlayRoute.TemplateBuilder },
                                onImportCsp2Sample = {
                                    repository.importCsp2Backup(
                                        """{"characters":[{"name":"Lyra Vance","birthday":"3A-394-05-10","fields":[{"question":"Trait","answer":"Quiet archivist"}]}],"items":[{"name":"Prism Compass","description":"Tracks resonant rifts."}]}"""
                                    )
                                },
                                onTestSemanticMerge = {
                                    repository.runSemanticMergeDemo(
                                        base = "---\nname: Aria Vance\nstatus: alive\n---\n\nOriginal backstory.",
                                        ours = "---\nname: Aria Vance\nstatus: missing\n---\n\nOriginal backstory.",
                                        theirs = "---\nname: Aria Vance\nstatus: alive\n---\n\nExpanded backstory from desktop."
                                    )
                                }
                            )

                            TopDestination.WORLD -> WorldExplorerScreen(
                                entities = entities,
                                onOpenEntity = ::openEntity,
                                onOpenTemplateBuilder = { overlay = OverlayRoute.TemplateBuilder }
                            )

                            TopDestination.STORY -> StoryStudioScreen(
                                chapters = chapters,
                                entities = entities,
                                timeline = timeline,
                                issues = issues,
                                onOpenSceneWriter = { overlay = OverlayRoute.WriteScene(it.id) },
                                onOpenEntityById = ::openEntityById,
                                onCompileFormat = repository::compileManuscript
                            )

                            TopDestination.GRAPH -> GraphAndMapScreen(
                                entities = entities,
                                mapPins = mapPins,
                                buildGraph = repository::buildGraph,
                                onAddPin = repository::addMapPin,
                                onOpenEntity = ::openEntity
                            )
                        }
                    }
                }
            }
        }
    }

    if (showQuickSwitcher) {
        QuickSwitcherDialog(
            search = { q -> repository.searchHits(q) },
            onSelectId = { id ->
                showQuickSwitcher = false
                openEntityById(id)
            },
            onDismiss = { showQuickSwitcher = false }
        )
    }

    peekEntity?.let { target ->
        LorePeekSheet(
            entity = target,
            onOpenFull = { doc ->
                peekEntity = null
                openEntity(doc)
            },
            onDismiss = { peekEntity = null }
        )
    }
}
