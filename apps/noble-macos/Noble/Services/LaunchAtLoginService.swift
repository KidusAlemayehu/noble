import Foundation
import ServiceManagement

@MainActor
public final class LaunchAtLoginService: ObservableObject {
    @Published public private(set) var statusDescription: String = ""

    public init() {
        refreshStatus()
    }

    public var isAvailableInCurrentProcess: Bool {
        Bundle.main.bundleURL.pathExtension == "app"
    }

    public func setEnabled(_ enabled: Bool) -> Bool {
        guard isAvailableInCurrentProcess else {
            statusDescription = "Package Noble as Noble.app to register Launch at Login."
            return false
        }

        do {
            if enabled {
                if SMAppService.mainApp.status != .enabled {
                    try SMAppService.mainApp.register()
                }
            } else if SMAppService.mainApp.status == .enabled {
                try SMAppService.mainApp.unregister()
            }
            refreshStatus()
            return true
        } catch {
            statusDescription = "Could not update Launch at Login: \(error.localizedDescription)"
            return false
        }
    }

    public func refreshStatus() {
        guard isAvailableInCurrentProcess else {
            statusDescription = "Requires bundled Noble.app"
            return
        }

        switch SMAppService.mainApp.status {
        case .enabled:
            statusDescription = "Enabled"
        case .requiresApproval:
            statusDescription = "Pending approval in System Settings > Login Items"
        case .notRegistered:
            statusDescription = "Disabled"
        case .notFound:
            statusDescription = "Service registration unavailable"
        @unknown default:
            statusDescription = "Unknown status"
        }
    }
}
