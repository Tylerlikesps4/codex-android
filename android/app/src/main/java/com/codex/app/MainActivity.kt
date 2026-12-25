package com.codex.app

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.material3.windowsizeclass.ExperimentalMaterial3WindowSizeClassApi
import androidx.compose.material3.windowsizeclass.calculateWindowSizeClass
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import com.codex.app.data.VaultRepository
import com.codex.app.ui.CodexAppShell
import com.codex.app.ui.theme.CodexTheme
import com.codex.app.ui.theme.CodexThemeMode

class MainActivity : ComponentActivity() {

    @OptIn(ExperimentalMaterial3WindowSizeClassApi::class)
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()

        val sharedQuickCapture = if (intent?.action == Intent.ACTION_SEND && intent.type == "text/plain") {
            intent.getStringExtra(Intent.EXTRA_TEXT)
        } else {
            null
        }

        val repository = VaultRepository(filesDir)
        if (!sharedQuickCapture.isNullOrBlank()) {
            repository.appendQuickCapture(sharedQuickCapture)
        }

        setContent {
            val windowSizeClass = calculateWindowSizeClass(this)
            var themeMode by remember { mutableStateOf(CodexThemeMode.SYSTEM) }

            CodexTheme(mode = themeMode) {
                CodexAppShell(
                    repository = repository,
                    windowSizeClass = windowSizeClass,
                    themeMode = themeMode,
                    onThemeModeChange = { themeMode = it }
                )
            }
        }
    }
}
