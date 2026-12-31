import Cocoa
import FlutterMacOS

@main
class AppDelegate: FlutterAppDelegate {
  /// Files asked for before the window could take them.
  private var waiting: [String] = []
  private var files: FlutterMethodChannel?

  /// Called by the window once it is there.
  func connect(_ messenger: FlutterBinaryMessenger) {
    let channel = FlutterMethodChannel(name: "workbook/files", binaryMessenger: messenger)
    channel.setMethodCallHandler { [weak self] call, result in
      guard call.method == "atStart", let self else { return result(FlutterMethodNotImplemented) }
      result(self.waiting)
      self.waiting = []
      self.files = channel
    }
  }

  override func application(_ application: NSApplication, open urls: [URL]) {
    // Files by their paths; an invitation as the link it is.
    for path in urls.map({ $0.isFileURL ? $0.path : $0.absoluteString }) {
      if let files { files.invokeMethod("open", arguments: path) } else { waiting.append(path) }
    }
  }

  override func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
    return true
  }

  override func applicationSupportsSecureRestorableState(_ app: NSApplication) -> Bool {
    return true
  }
}
