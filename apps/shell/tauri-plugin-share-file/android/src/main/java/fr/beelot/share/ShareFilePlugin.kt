package fr.beelot.share

import android.app.Activity
import android.content.Intent
import androidx.core.content.FileProvider
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import android.util.Base64
import java.io.File

/**
 * Shares a game file through Android's share sheet. The file goes to the app's cache folder under `exports/`, which is
 * the only folder the FileProvider shares. Older exports are removed first, so the folder holds one file at a time.
 */
@TauriPlugin
class ShareFilePlugin(private val activity: Activity) : Plugin(activity) {

    @Command
    fun share(invoke: Invoke) {
        val name = invoke.getArgs().getString("name")
        val data = invoke.getArgs().getString("data")
        if (name == null || data == null || !Regex("^[\\w.-]+$").matches(name) || name.startsWith(".")) {
            invoke.reject("The file name is not valid")
            return
        }
        try {
            val folder = File(activity.cacheDir, "exports").apply { mkdirs() }
            folder.listFiles()?.forEach { it.delete() }
            val file = File(folder, name)
            file.writeBytes(Base64.decode(data, Base64.DEFAULT))
            val uri = FileProvider.getUriForFile(activity, "${activity.packageName}.shareexports", file)
            val send = Intent(Intent.ACTION_SEND).apply {
                type = "application/json"
                putExtra(Intent.EXTRA_STREAM, uri)
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }
            activity.startActivity(Intent.createChooser(send, name))
            invoke.resolve(JSObject())
        } catch (error: Exception) {
            invoke.reject(error.message ?: "The file could not be shared")
        }
    }
}
