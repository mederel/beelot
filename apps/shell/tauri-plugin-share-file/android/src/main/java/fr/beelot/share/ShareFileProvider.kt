package fr.beelot.share

import androidx.core.content.FileProvider

/**
 * The provider that shares the exported game file. Its own class, so it doesn't clash with the FileProvider the Tauri app
 * declares; it shares only the folder in share_file_paths.xml.
 */
class ShareFileProvider : FileProvider()
