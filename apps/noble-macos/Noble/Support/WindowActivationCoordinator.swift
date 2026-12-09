import AppKit
import Combine
import Foundation

@MainActor
public final class WindowActivationCoordinator: NSObject, NSApplicationDelegate, ObservableObject {
    public static let calendarWindowID = "calendar-window"
    private var openStandardWindowCount = 0

    public func applyAppearance(_ mode: AppAppearance) {
        guard let app = NSApp else { return }
        switch mode {
        case .system:
            app.appearance = nil
        case .light:
            app.appearance = NSAppearance(named: .aqua)
        case .dark:
            app.appearance = NSAppearance(named: .darkAqua)
        }
    }

    public func activateForWindow() {
        NSApp?.setActivationPolicy(.regular)
        NSApp?.activate(ignoringOtherApps: true)
    }

    public func openSettingsWindow() {
        activateForWindow()
        // Supports both macOS 14+ (`showSettingsWindow:`) and macOS 13 (`showPreferencesWindow:`).
        if !NSApp.sendAction(Selector(("showSettingsWindow:")), to: nil, from: nil) {
            NSApp.sendAction(Selector(("showPreferencesWindow:")), to: nil, from: nil)
        }
    }

    public func applicationDidFinishLaunching(_ notification: Notification) {
        NotificationCenter.default.addObserver(
            self,
            selector: #selector(handleWindowCountChange),
            name: NSWindow.willCloseNotification,
            object: nil
        )
    }

    public func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        false
    }

    @objc private func handleWindowCountChange(_ notification: Notification) {
        DispatchQueue.main.async {
            let hasVisibleStandardWindow = NSApp.windows.contains { window in
                window.isVisible
                    && window.styleMask.contains(.titled)
                    && window.className.contains("StatusBar") == false
            }
            if !hasVisibleStandardWindow {
                NSApp.setActivationPolicy(.accessory)
            }
        }
    }

    public func registerWindowOpened() {
        openStandardWindowCount += 1
        activateForWindow()
    }

    public func registerWindowClosed() {
        openStandardWindowCount = max(0, openStandardWindowCount - 1)
    }
}
