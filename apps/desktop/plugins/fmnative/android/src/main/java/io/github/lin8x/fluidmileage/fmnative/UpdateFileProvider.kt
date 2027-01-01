package io.github.lin8x.fluidmileage.fmnative

import androidx.core.content.FileProvider

// A distinct class so the manifest merger keeps this provider separate from the app's own FileProvider.
class UpdateFileProvider : FileProvider()
