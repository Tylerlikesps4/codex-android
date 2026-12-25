package com.codex.app.ui.theme

import android.os.Build
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext

enum class CodexThemeMode(val label: String) {
    SYSTEM("Material You"),
    LIGHT("Daylight"),
    DARK("Midnight"),
    AMOLED("AMOLED Black"),
    SEPIA("Sepia Paper")
}

private val LightColors = lightColorScheme(
    primary = Color(0xFF4F378B),
    onPrimary = Color(0xFFFFFFFF),
    primaryContainer = Color(0xFFEADDFF),
    onPrimaryContainer = Color(0xFF21005D),
    secondary = Color(0xFF625B71),
    onSecondary = Color(0xFFFFFFFF),
    background = Color(0xFFFCF8FF),
    onBackground = Color(0xFF1C1B1F),
    surface = Color(0xFFFCF8FF),
    onSurface = Color(0xFF1C1B1F),
    surfaceVariant = Color(0xFFE7E0EC),
    onSurfaceVariant = Color(0xFF49454F)
)

private val DarkColors = darkColorScheme(
    primary = Color(0xFFD0BCFF),
    onPrimary = Color(0xFF381E72),
    primaryContainer = Color(0xFF4F378B),
    onPrimaryContainer = Color(0xFFEADDFF),
    secondary = Color(0xFFCCC2DC),
    onSecondary = Color(0xFF332D41),
    background = Color(0xFF141218),
    onBackground = Color(0xFFE6E1E5),
    surface = Color(0xFF141218),
    onSurface = Color(0xFFE6E1E5),
    surfaceVariant = Color(0xFF2B2930),
    onSurfaceVariant = Color(0xFFCAC4D0)
)

private val AmoledColors = DarkColors.copy(
    background = Color(0xFF000000),
    surface = Color(0xFF000000),
    surfaceVariant = Color(0xFF16161A)
)

private val SepiaColors = lightColorScheme(
    primary = Color(0xFF7A4B2A),
    onPrimary = Color(0xFFFFFBF5),
    primaryContainer = Color(0xFFF3DEC8),
    onPrimaryContainer = Color(0xFF3A1E0A),
    secondary = Color(0xFF6B5948),
    onSecondary = Color(0xFFFFFBF5),
    background = Color(0xFFF6EFE2),
    onBackground = Color(0xFF2B2118),
    surface = Color(0xFFF6EFE2),
    onSurface = Color(0xFF2B2118),
    surfaceVariant = Color(0xFFE9DEC9),
    onSurfaceVariant = Color(0xFF524334)
)

@Composable
fun CodexTheme(
    mode: CodexThemeMode = CodexThemeMode.SYSTEM,
    content: @Composable () -> Unit
) {
    val context = LocalContext.current
    val darkSystem = isSystemInDarkTheme()
    val colors = when (mode) {
        CodexThemeMode.SYSTEM -> {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                if (darkSystem) dynamicDarkColorScheme(context) else dynamicLightColorScheme(context)
            } else {
                if (darkSystem) DarkColors else LightColors
            }
        }
        CodexThemeMode.LIGHT -> LightColors
        CodexThemeMode.DARK -> DarkColors
        CodexThemeMode.AMOLED -> AmoledColors
        CodexThemeMode.SEPIA -> SepiaColors
    }

    MaterialTheme(
        colorScheme = colors,
        content = content
    )
}
