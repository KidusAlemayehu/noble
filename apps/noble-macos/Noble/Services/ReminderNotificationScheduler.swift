import Foundation
import UserNotifications

@MainActor
public final class ReminderNotificationScheduler: ObservableObject {
    @Published public private(set) var authorizationSummary: String = "Checking..."
    @Published public private(set) var isAuthorized: Bool = false
    @Published public private(set) var lastSyncError: String?

    private static let identifierPrefix = "noble.reminder."

    public init() {}

    public var isNotificationCenterAvailable: Bool {
        Bundle.main.bundleURL.pathExtension == "app"
    }

    public func refreshAuthorizationStatus() async {
        guard isNotificationCenterAvailable else {
            isAuthorized = false
            authorizationSummary = "Requires Noble.app bundle"
            return
        }

        let settings = await UNUserNotificationCenter.current().notificationSettings()
        switch settings.authorizationStatus {
        case .authorized, .provisional:
            isAuthorized = true
            authorizationSummary = "Allowed"
        case .denied:
            isAuthorized = false
            authorizationSummary = "Denied in System Settings > Notifications"
        case .notDetermined:
            isAuthorized = false
            authorizationSummary = "Not requested yet"
        @unknown default:
            isAuthorized = false
            authorizationSummary = "Unavailable"
        }
    }

    public func requestAuthorization() async -> Bool {
        guard isNotificationCenterAvailable else {
            authorizationSummary = "Package Noble as Noble.app to enable notifications"
            return false
        }

        do {
            let granted = try await UNUserNotificationCenter.current().requestAuthorization(
                options: [.alert, .sound, .badge]
            )
            await refreshAuthorizationStatus()
            return granted
        } catch {
            lastSyncError = error.localizedDescription
            await refreshAuthorizationStatus()
            return false
        }
    }

    public func syncScheduledNotifications(
        using client: NobleEngineClient,
        timezone: String,
        enabled: Bool
    ) async {
        guard isNotificationCenterAvailable else {
            return
        }

        let center = UNUserNotificationCenter.current()
        let pending = await center.pendingNotificationRequests()
        let existingIds = pending
            .map(\.identifier)
            .filter { $0.hasPrefix(Self.identifierPrefix) }
        if !existingIds.isEmpty {
            center.removePendingNotificationRequests(withIdentifiers: existingIds)
        }

        await refreshAuthorizationStatus()
        guard enabled, isAuthorized else {
            return
        }

        do {
            // Cap at 60 to stay comfortably within macOS 64-notification per-app limit.
            let upcoming = try await client.fetchUpcomingReminders(
                timezone: timezone,
                horizonDays: 60,
                limit: 60
            )
            let cal = Calendar.current
            for item in upcoming.reminders {
                let fireDate = Date(timeIntervalSince1970: TimeInterval(item.triggerEpoch))
                guard fireDate > Date() else { continue }

                let comps = cal.dateComponents(
                    [.year, .month, .day, .hour, .minute, .second],
                    from: fireDate
                )
                let content = UNMutableNotificationContent()
                content.title = item.title
                content.subtitle = "\(item.occurrenceEthiopian) (\(item.occurrenceGregorian))"
                content.body = item.description.isEmpty
                    ? "Upcoming Ethiopian calendar event"
                    : item.description
                content.sound = .default

                let trigger = UNCalendarNotificationTrigger(dateMatching: comps, repeats: false)
                let request = UNNotificationRequest(
                    identifier: "\(Self.identifierPrefix)\(item.dedupKey)",
                    content: content,
                    trigger: trigger
                )
                try await center.add(request)
            }
            lastSyncError = nil
        } catch {
            lastSyncError = error.localizedDescription
        }
    }
}
