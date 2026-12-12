import NobleAppCore
import SwiftUI

@main
struct NobleApp: App {
    @NSApplicationDelegateAdaptor(WindowActivationCoordinator.self)
    private var appCoordinator

    @Environment(\.openWindow) private var openWindow
    @StateObject private var preferences: PreferencesStore
    @StateObject private var controller: NobleStateController
    @StateObject private var launchService = LaunchAtLoginService()
    @State private var didHandleLaunchWindow = false

    init() {
        let prefs = PreferencesStore()
        _preferences = StateObject(wrappedValue: prefs)
        _controller = StateObject(wrappedValue: NobleStateController(preferences: prefs))
    }

    var body: some Scene {
        MenuBarExtra {
            MenuBarPopoverView(
                controller: controller,
                preferences: preferences,
                onOpenCalendarWindow: openCalendarWindow,
                onOpenSettings: openSettingsWindow
            )
        } label: {
            Text(controller.menuBarLabel)
                .task {
                    appCoordinator.applyAppearance(preferences.appearance)
                    await controller.start()
                    if !didHandleLaunchWindow {
                        didHandleLaunchWindow = true
                        if preferences.openFullWindowOnLaunch || preferences.defaultView == .fullWindow {
                            openCalendarWindow()
                        }
                    }
                }
        }
        .menuBarExtraStyle(.window)

        Window("Noble Ethiopian Calendar", id: WindowActivationCoordinator.calendarWindowID) {
            CalendarWindowView(
                controller: controller,
                preferences: preferences,
                onOpenSettings: openSettingsWindow
            )
            .onAppear {
                appCoordinator.registerWindowOpened()
            }
            .onDisappear {
                appCoordinator.registerWindowClosed()
            }
        }
        .defaultSize(width: 820, height: 560)

        Settings {
            SettingsView(
                preferences: preferences,
                launchService: launchService,
                onAppearanceChange: { mode in
                    appCoordinator.applyAppearance(mode)
                }
            )
        }
    }

    private func openCalendarWindow() {
        appCoordinator.activateForWindow()
        openWindow(id: WindowActivationCoordinator.calendarWindowID)
    }

    private func openSettingsWindow() {
        appCoordinator.openSettingsWindow()
    }
}
