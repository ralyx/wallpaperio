import AppKit
import AVFoundation
import UniformTypeIdentifiers

// One muted player per screen. Retain the looper for exactly the window lifetime.
final class Surface {
    let window: NSWindow
    private var player: AVQueuePlayer?
    private var looper: AVPlayerLooper?

    init(screen: NSScreen, url: URL, paused: Bool) {
        window = NSWindow(contentRect: screen.frame, styleMask: .borderless,
                          backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        window.level = NSWindow.Level(rawValue: Int(CGWindowLevelForKey(.desktopWindow)) + 1)
        window.collectionBehavior = [.canJoinAllSpaces, .stationary, .ignoresCycle]
        window.ignoresMouseEvents = true
        window.hasShadow = false
        window.backgroundColor = .black
        window.setFrame(screen.frame, display: false)
        let view = NSView(frame: NSRect(origin: .zero, size: screen.frame.size))
        view.wantsLayer = true
        window.contentView = view
        if UTType(filenameExtension: url.pathExtension)?.conforms(to: .image) == true {
            view.layer?.contentsGravity = .resizeAspectFill
            view.layer?.contents = NSImage(contentsOf: url)
        } else {
            let queue = AVQueuePlayer()
            queue.isMuted = true
            player = queue
            looper = AVPlayerLooper(player: queue, templateItem: AVPlayerItem(url: url))
            let layer = AVPlayerLayer(player: queue)
            layer.frame = view.bounds
            layer.autoresizingMask = [.layerWidthSizable, .layerHeightSizable]
            layer.videoGravity = .resizeAspectFill
            view.layer?.addSublayer(layer)
            setPaused(paused)
        }
        window.orderFrontRegardless()
    }

    func setPaused(_ value: Bool) {
        if value { player?.pause() } else { player?.play() }
    }

    deinit {
        player?.pause()
        looper?.disableLooping()
        window.orderOut(nil)
        window.close()
    }
}

final class Wallpaperio: NSObject, NSApplicationDelegate {
    private var status: NSStatusItem!
    private var surfaces = [Surface]()
    private var files = [URL]()
    private var index = 0
    private var manuallyPaused = false
    private var sleeping = false
    private var paused: Bool { manuallyPaused || sleeping }
    private var timer: Timer?
    private let turkish = Locale.preferredLanguages.first?.hasPrefix("tr") ?? false
    private func text(_ en: String, _ tr: String) -> String { turkish ? tr : en }

    func applicationDidFinishLaunching(_ notification: Notification) {
        status = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        status.button?.image = NSImage(systemSymbolName: "photo.on.rectangle", accessibilityDescription: "Wallpaperio")
        status.button?.toolTip = "Wallpaperio"
        let center = NSWorkspace.shared.notificationCenter
        center.addObserver(self, selector: #selector(sleepScreens), name: NSWorkspace.screensDidSleepNotification, object: nil)
        center.addObserver(self, selector: #selector(wakeScreens), name: NSWorkspace.screensDidWakeNotification, object: nil)
        let saved = UserDefaults.standard.stringArray(forKey: "playlist") ?? []
        files = saved.filter { FileManager.default.isReadableFile(atPath: $0) }.map { URL(fileURLWithPath: $0) }
        refresh()
        if files.isEmpty { choose() }
    }

    func applicationDidChangeScreenParameters(_ notification: Notification) {
        if status != nil { refresh() }
    }

    @objc private func choose() {
        let panel = NSOpenPanel()
        panel.title = text("Choose wallpapers", "Duvar kâğıtlarını seçin")
        panel.allowsMultipleSelection = true
        panel.canChooseDirectories = false
        panel.allowedContentTypes = [.mpeg4Movie, .quickTimeMovie, .jpeg, .png, .heic]
        NSApp.activate(ignoringOtherApps: true)
        guard panel.runModal() == .OK, !panel.urls.isEmpty else { return }
        files = panel.urls
        index = 0
        UserDefaults.standard.set(files.map(\.path), forKey: "playlist")
        refresh()
    }

    @objc private func next() {
        guard !files.isEmpty else { return }
        index = (index + 1) % files.count
        refresh()
    }

    @objc private func toggle() { manuallyPaused.toggle(); updatePlayback() }
    @objc private func sleepScreens() { sleeping = true; updatePlayback() }
    @objc private func wakeScreens() { sleeping = false; updatePlayback() }
    @objc private func quit() { NSApp.terminate(nil) }

    private func refresh() {
        surfaces.removeAll()
        if !files.isEmpty {
            surfaces = NSScreen.screens.map { Surface(screen: $0, url: files[index], paused: paused) }
        }
        updatePlayback()
    }

    private func updatePlayback() {
        for surface in surfaces { surface.setPaused(paused) }
        timer?.invalidate()
        if !paused && files.count > 1 {
            timer = Timer.scheduledTimer(timeInterval: 300, target: self, selector: #selector(next), userInfo: nil, repeats: false)
        }
        let menu = NSMenu()
        func add(_ title: String, _ action: Selector, _ key: String) {
            menu.addItem(withTitle: title, action: action, keyEquivalent: key).target = self
        }
        if !files.isEmpty {
            menu.addItem(withTitle: files[index].lastPathComponent, action: nil, keyEquivalent: "")
            menu.addItem(.separator())
        }
        add(text("Choose wallpapers…", "Duvar kâğıtlarını seç…"), #selector(choose), "o")
        if files.count > 1 { add(text("Next wallpaper", "Sıradaki duvar kâğıdı"), #selector(next), "n") }
        if !files.isEmpty {
            add(manuallyPaused ? text("Resume", "Devam et") : text("Pause", "Duraklat"), #selector(toggle), "p")
        }
        menu.addItem(.separator())
        add(text("Quit Wallpaperio", "Wallpaperio’dan çık"), #selector(quit), "q")
        status.menu = menu
    }
}

let application = NSApplication.shared
let delegate = Wallpaperio()
application.setActivationPolicy(.accessory)
application.delegate = delegate
application.run()
