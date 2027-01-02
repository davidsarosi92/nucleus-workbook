import Flutter
import UIKit

@main
@objc class AppDelegate: FlutterAppDelegate, FlutterImplicitEngineDelegate {
  /// Files asked for before the window could take them.
  private var waiting: [String] = []
  private var files: FlutterMethodChannel?
  private var taking = false

  override func application(
    _ application: UIApplication,
    didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]?
  ) -> Bool {
    return super.application(application, didFinishLaunchingWithOptions: launchOptions)
  }

  func didInitializeImplicitFlutterEngine(_ engineBridge: FlutterImplicitEngineBridge) {
    GeneratedPluginRegistrant.register(with: engineBridge.pluginRegistry)
    let channel = FlutterMethodChannel(
      name: "workbook/files", binaryMessenger: engineBridge.applicationRegistrar.messenger())
    channel.setMethodCallHandler { [weak self] call, result in
      guard let self else { return result(nil) }
      switch call.method {
      case "folders":
        result(self.folders())
      case "atStart":
        result(self.waiting)
        self.waiting = []
        self.taking = true
      case "give":
        self.give(URL(fileURLWithPath: call.arguments as! String), result)
      case "browse":
        if let url = URL(string: call.arguments as! String) { UIApplication.shared.open(url) }
        result(nil)
      default:
        result(FlutterMethodNotImplemented)
      }
    }
    files = channel
  }

  private var passing: URL { FileManager.default.temporaryDirectory.appendingPathComponent("passing") }

  private func folders() -> [String: String] {
    let m = FileManager.default
    let data = m.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0].appendingPathComponent("Nucleus Workbook")
    return [
      // What the Files app shows of the program.
      "files": m.urls(for: .documentDirectory, in: .userDomainMask)[0].path,
      "data": data.path,
      "passing": passing.path,
      "machine": UIDevice.current.name,
    ]
  }

  /// The system's own sheet: to send it, save it elsewhere, or print it.
  private func give(_ file: URL, _ result: @escaping FlutterResult) {
    let scene = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first
    guard var top = scene?.windows.first(where: { $0.isKeyWindow })?.rootViewController else { return result(nil) }
    while let next = top.presentedViewController { top = next }
    let sheet = UIActivityViewController(activityItems: [file], applicationActivities: nil)
    // On an iPad it points at something.
    sheet.popoverPresentationController?.sourceView = top.view
    sheet.popoverPresentationController?.sourceRect = CGRect(x: top.view.bounds.midX, y: 60, width: 1, height: 1)
    top.present(sheet, animated: true) { result(nil) }
  }

  /// What another program hands over: a file, of which a copy is taken, or an
  /// invitation as the link it is.
  func take(_ url: URL) {
    var what = url.absoluteString
    if url.isFileURL {
      let mine = url.startAccessingSecurityScopedResource()
      defer { if mine { url.stopAccessingSecurityScopedResource() } }
      let folder = FileManager.default.temporaryDirectory.appendingPathComponent("taken-\(UUID().uuidString)")
      let copy = folder.appendingPathComponent(url.lastPathComponent)
      do {
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        try FileManager.default.copyItem(at: url, to: copy)
      } catch { return }
      what = copy.path
    }
    if taking { files?.invokeMethod("open", arguments: what) } else { waiting.append(what) }
  }
}
