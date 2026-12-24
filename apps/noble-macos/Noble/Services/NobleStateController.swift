import AppKit
import Combine
import Foundation

@MainActor
public final class NobleStateController: ObservableObject {
    @Published public private(set) var todayReport: DateReport?
    @Published public private(set) var menuBarReport: DateReport?
    @Published public private(set) var currentMonth: MonthCalendar?
    @Published public var selectedDay: MonthDay?
    @Published public private(set) var isLoading: Bool = false
    @Published public private(set) var errorMessage: String?
    @Published public private(set) var eventsList: [StoredEventItem] = []
    @Published public var eventFilter: EventFilterOption = .upcoming
    @Published public var eventSearch: String = ""
    @Published public private(set) var availableUpdate: UpdateInfo?
    @Published public private(set) var updateStatusMessage: String = ""

    public let notificationScheduler = ReminderNotificationScheduler()

    public let preferences: PreferencesStore
    private let client: NobleEngineClient
    private var displayedYear: Int?
    private var displayedMonth: Int?
    private var refreshTimer: Timer?
    private var cancellables: Set<AnyCancellable> = []

    public init(preferences: PreferencesStore, client: NobleEngineClient = NobleEngineClient()) {
        self.preferences = preferences
        self.client = client

        preferences.objectWillChange
            .debounce(for: .milliseconds(75), scheduler: RunLoop.main)
            .sink { [weak self] _ in
                Task { @MainActor [weak self] in
                    await self?.refreshAll()
                }
            }
            .store(in: &cancellables)

        observeSystemTimeChanges()
    }

    deinit {
        refreshTimer?.invalidate()
    }

    public var menuBarLabel: String {
        guard let report = menuBarReport ?? todayReport else {
            return "Noble"
        }
        return NobleEngineClient.formatMenuBarTitle(
            from: report,
            showDate: preferences.menuBarShowDate,
            showClock: preferences.menuBarShowClock,
            showGregorian: preferences.menuBarShowGregorian,
            compact: preferences.menuBarCompact
        )
    }

    public func start() async {
        await refreshAll()
        await checkForUpdates(force: false)
    }

    public func checkForUpdates(force: Bool = true) async {
        guard force || preferences.checkForUpdates else {
            availableUpdate = nil
            return
        }
        let current = UpdateCheckerService.installedAppVersion()
        let now = Date().timeIntervalSince1970
        var latest = preferences.latestKnownVersion
        var releaseURL = UpdateCheckerService.defaultReleasesURL

        if force || (now - preferences.lastUpdateCheckUnix >= UpdateCheckerService.checkIntervalSeconds) {
            if let remote = await UpdateCheckerService.fetchLatestRelease() {
                preferences.lastUpdateCheckUnix = now
                preferences.latestKnownVersion = remote.version
                latest = remote.version
                releaseURL = remote.url
                if force {
                    updateStatusMessage = UpdateCheckerService.isUpdateAvailable(
                        current: current,
                        latest: latest
                    ) ? "Update available: v\(latest)" : "You're up to date (v\(current))."
                }
            } else if force {
                updateStatusMessage = "Could not reach GitHub Releases."
            }
        }

        let dismissed = force ? "" : preferences.dismissedUpdateVersion
        if UpdateCheckerService.isUpdateAvailable(current: current, latest: latest, dismissed: dismissed) {
            availableUpdate = UpdateInfo(
                currentVersion: current,
                latestVersion: latest,
                releaseURL: releaseURL
            )
        } else {
            availableUpdate = nil
        }
    }

    public func dismissAvailableUpdate() {
        if let version = availableUpdate?.latestVersion {
            preferences.dismissedUpdateVersion = version
        }
        availableUpdate = nil
    }
        scheduleNextRefreshTimer()
    }

    public func stop() {
        refreshTimer?.invalidate()
        refreshTimer = nil
    }

    public func refreshAll() async {
        do {
            try preferences.validateConfiguration()
        } catch {
            errorMessage = error.localizedDescription
            return
        }

        isLoading = true
        defer { isLoading = false }

        do {
            async let todayTask = client.fetchToday(
                locale: preferences.locale,
                numerals: preferences.numerals,
                dateFormat: preferences.dateFormat,
                weekStart: preferences.weekStart,
                timezone: preferences.effectiveTimezone,
                showTime: preferences.showTime,
                includeSeconds: preferences.includeSeconds,
                showHolidays: preferences.showHolidays,
                includeIslamic: preferences.includeIslamic,
                publicOnly: preferences.publicOnly,
                holidayLimit: preferences.holidayLimit
            )

            let menuNumerals = preferences.effectiveMenuBarNumerals
            let needsSeparateMenuReport = menuNumerals != preferences.numerals
                || preferences.menuBarShowClock != preferences.showTime

            let fetchedToday = try await todayTask
            let fetchedMenu: DateReport
            if needsSeparateMenuReport {
                fetchedMenu = try await client.fetchToday(
                    locale: preferences.locale,
                    numerals: menuNumerals,
                    dateFormat: preferences.dateFormat,
                    weekStart: preferences.weekStart,
                    timezone: preferences.effectiveTimezone,
                    showTime: preferences.menuBarShowClock,
                    includeSeconds: preferences.includeSeconds,
                    showHolidays: false,
                    includeIslamic: false,
                    publicOnly: false,
                    holidayLimit: 1
                )
            } else {
                fetchedMenu = fetchedToday
            }

            let targetYear = displayedYear ?? fetchedToday.ethiopianYear
            let targetMonth = displayedMonth ?? fetchedToday.ethiopianMonth

            let fetchedMonth = try await client.fetchMonth(
                year: targetYear,
                month: targetMonth,
                locale: preferences.locale,
                numerals: preferences.numerals,
                dateFormat: preferences.dateFormat,
                weekStart: preferences.weekStart,
                timezone: preferences.effectiveTimezone,
                showHolidays: preferences.showHolidays,
                includeIslamic: preferences.includeIslamic,
                publicOnly: preferences.publicOnly
            )

            let eventsRes = try await client.listEvents(
                filter: eventFilter,
                search: eventSearch.isEmpty ? nil : eventSearch,
                timezone: preferences.effectiveTimezone
            )

            todayReport = fetchedToday
            menuBarReport = fetchedMenu
            currentMonth = fetchedMonth
            eventsList = eventsRes.events
            syncSelectedDay(with: fetchedMonth)
            errorMessage = nil
            scheduleNextRefreshTimer()
            await syncNotifications()
        } catch {
            errorMessage = error.localizedDescription
        }
    }


    public func refreshEventsOnly() async {
        do {
            let res = try await client.listEvents(
                filter: eventFilter,
                search: eventSearch.isEmpty ? nil : eventSearch,
                timezone: preferences.effectiveTimezone
            )
            eventsList = res.events
            errorMessage = nil
        } catch {
            errorMessage = error.localizedDescription
        }
    }

    public func createEvent(
        title: String,
        description: String,
        startDate: String,
        startTime: String?,
        durationMinutes: Int?,
        recurrence: RecurrenceRulePayload?,
        reminders: [ReminderOffsetPayload],
        remindersEnabled: Bool
    ) async -> String? {
        do {
            _ = try await client.createEvent(
                title: title,
                description: description,
                startDate: startDate,
                startTime: startTime,
                durationMinutes: durationMinutes,
                recurrence: recurrence,
                reminders: reminders,
                remindersEnabled: remindersEnabled
            )
            await refreshAll()
            return nil
        } catch {
            return error.localizedDescription
        }
    }

    public func updateEvent(
        eventId: String,
        title: String,
        description: String,
        startDate: String,
        startTime: String?,
        durationMinutes: Int?,
        recurrence: RecurrenceRulePayload?,
        reminders: [ReminderOffsetPayload],
        remindersEnabled: Bool
    ) async -> String? {
        do {
            _ = try await client.updateEvent(
                eventId: eventId,
                title: title,
                description: description,
                startDate: startDate,
                startTime: startTime,
                durationMinutes: durationMinutes,
                recurrence: recurrence,
                reminders: reminders,
                remindersEnabled: remindersEnabled
            )
            await refreshAll()
            return nil
        } catch {
            return error.localizedDescription
        }
    }

    public func deleteEvent(id: String) async {
        do {
            _ = try await client.deleteEvent(eventId: id)
            await refreshAll()
        } catch {
            errorMessage = error.localizedDescription
        }
    }

    public func syncNotifications() async {
        do {
            try await client.setReminderSettings(
                remindersEnabled: preferences.remindersEnabled,
                defaultReminderMinutes: preferences.defaultReminderMinutes
            )
        } catch {
            errorMessage = error.localizedDescription
        }
        await notificationScheduler.syncScheduledNotifications(
            using: client,
            timezone: preferences.effectiveTimezone,
            enabled: preferences.remindersEnabled
        )
    }

    public func loadMonth(year: Int, month: Int) async {
        displayedYear = year
        displayedMonth = month
        isLoading = true
        defer { isLoading = false }

        do {
            try preferences.validateConfiguration()
            let fetchedMonth = try await client.fetchMonth(
                year: year,
                month: month,
                locale: preferences.locale,
                numerals: preferences.numerals,
                dateFormat: preferences.dateFormat,
                weekStart: preferences.weekStart,
                timezone: preferences.effectiveTimezone,
                showHolidays: preferences.showHolidays,
                includeIslamic: preferences.includeIslamic,
                publicOnly: preferences.publicOnly
            )
            currentMonth = fetchedMonth
            syncSelectedDay(with: fetchedMonth, preferToday: false)
            errorMessage = nil
        } catch {
            errorMessage = error.localizedDescription
        }
    }

    public func goToPreviousMonth() async {
        guard let month = currentMonth, let prevY = month.prevYear, let prevM = month.prevMonth else {
            return
        }
        await loadMonth(year: prevY, month: prevM)
    }

    public func goToNextMonth() async {
        guard let month = currentMonth else { return }
        await loadMonth(year: month.nextYear, month: month.nextMonth)
    }

    public func goToToday() async {
        displayedYear = nil
        displayedMonth = nil
        selectedDay = nil
        await refreshAll()
        if let todayIso = todayReport?.ethiopian,
           let todayCell = currentMonth?.days.first(where: { $0.ethiopian == todayIso })
        {
            selectedDay = todayCell
        }
    }

    public func moveSelection(byDays delta: Int) async {
        guard let month = currentMonth else { return }
        let currentIndex = selectedDay.flatMap { sel in
            month.days.firstIndex(where: { $0.ethiopian == sel.ethiopian })
        } ?? month.days.firstIndex(where: { $0.isToday }) ?? 0

        let target = currentIndex + delta
        if (0..<month.days.count).contains(target) {
            selectedDay = month.days[target]
        } else if target < 0, let prevY = month.prevYear, let prevM = month.prevMonth {
            await loadMonth(year: prevY, month: prevM)
            if let updated = currentMonth {
                selectedDay = updated.days.last
            }
        } else if target >= month.days.count {
            await loadMonth(year: month.nextYear, month: month.nextMonth)
            if let updated = currentMonth {
                selectedDay = updated.days.first
            }
        }
    }

    private func syncSelectedDay(with month: MonthCalendar, preferToday: Bool = true) {
        if let current = selectedDay,
           let matching = month.days.first(where: { $0.ethiopian == current.ethiopian })
        {
            selectedDay = matching
            return
        }
        if preferToday, let todayCell = month.days.first(where: { $0.isToday }) {
            selectedDay = todayCell
            return
        }
        selectedDay = month.days.first
    }

    private func scheduleNextRefreshTimer() {
        refreshTimer?.invalidate()

        let now = Date()
        let interval: TimeInterval
        if preferences.menuBarShowClock || preferences.showTime {
            if preferences.includeSeconds {
                interval = 1.0
            } else {
                let sec = Calendar.current.component(.second, from: now)
                interval = TimeInterval(max(1, 60 - sec))
            }
        } else {
            let cal = Calendar.current
            if let tomorrow = cal.nextDate(
                after: now,
                matching: DateComponents(hour: 0, minute: 0, second: 2),
                matchingPolicy: .nextTime
            ) {
                interval = max(5.0, tomorrow.timeIntervalSince(now))
            } else {
                interval = 3600.0
            }
        }

        let timer = Timer(timeInterval: interval, repeats: false) { [weak self] _ in
            Task { @MainActor [weak self] in
                await self?.refreshAll()
            }
        }
        timer.tolerance = preferences.includeSeconds ? 0.1 : 1.0
        RunLoop.main.add(timer, forMode: .common)
        refreshTimer = timer
    }

    private func observeSystemTimeChanges() {
        let workspaceCenter = NSWorkspace.shared.notificationCenter
        workspaceCenter.publisher(for: NSWorkspace.didWakeNotification)
            .sink { [weak self] _ in
                Task { @MainActor [weak self] in
                    await self?.refreshAll()
                }
            }
            .store(in: &cancellables)

        NotificationCenter.default.publisher(for: .NSSystemClockDidChange)
            .merge(with: NotificationCenter.default.publisher(for: .NSSystemTimeZoneDidChange))
            .sink { [weak self] _ in
                Task { @MainActor [weak self] in
                    await self?.refreshAll()
                }
            }
            .store(in: &cancellables)
    }
}
