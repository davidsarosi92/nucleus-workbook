package org.nucleusdb.workbook

import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.OpenableColumns
import androidx.core.content.FileProvider
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel
import java.io.File
import java.util.UUID

class MainActivity : FlutterActivity() {
    private var files: MethodChannel? = null

    /** What was asked for before the window could take it. */
    private val waiting = mutableListOf<String>()
    private var taking = false

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        val channel = MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "workbook/files")
        channel.setMethodCallHandler { call, result ->
            when (call.method) {
                "folders" -> result.success(
                    mapOf(
                        "files" to File(filesDir, "workbooks").path,
                        "data" to File(filesDir, "data").path,
                        "passing" to File(cacheDir, "passing").path,
                        "machine" to Build.MODEL,
                    ),
                )
                "atStart" -> {
                    result.success(waiting.toList())
                    waiting.clear()
                    taking = true
                }
                "give" -> {
                    give(File(call.arguments as String))
                    result.success(null)
                }
                "browse" -> {
                    startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(call.arguments as String)))
                    result.success(null)
                }
                else -> result.notImplemented()
            }
        }
        files = channel
        // Not again when the system builds the window anew.
        if (intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY == 0) take(intent)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        take(intent)
    }

    /** The system's own sheet: to send it, or to save it elsewhere. */
    private fun give(file: File) {
        val uri = FileProvider.getUriForFile(this, "$packageName.files", file)
        val send = Intent(Intent.ACTION_SEND).apply {
            type = contentResolver.getType(uri) ?: "application/octet-stream"
            putExtra(Intent.EXTRA_STREAM, uri)
            clipData = android.content.ClipData.newRawUri(file.name, uri)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        startActivity(Intent.createChooser(send, file.name))
    }

    /** A file of another program, of which a copy is taken; or an invitation. */
    private fun take(intent: Intent) {
        if (intent.action != Intent.ACTION_VIEW) return
        val uri = intent.data ?: return
        // Once.
        intent.action = Intent.ACTION_MAIN
        if (uri.scheme != "content") return hand(uri.toString())
        val name = contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use {
            if (it.moveToFirst()) it.getString(0) else null
        } ?: return
        // Away from the window: it may come from the network.
        Thread {
            val folder = File(cacheDir, "taken/${UUID.randomUUID()}").apply { mkdirs() }
            // Its name only: whoever gives it could name a folder above.
            val copy = File(folder, File(name).name)
            val whole = runCatching {
                contentResolver.openInputStream(uri)!!.use { from -> copy.outputStream().use { from.copyTo(it) } }
            }.isSuccess
            if (whole) runOnUiThread { hand(copy.path) }
        }.start()
    }

    private fun hand(what: String) {
        if (taking) files?.invokeMethod("open", what) else waiting.add(what)
    }
}
