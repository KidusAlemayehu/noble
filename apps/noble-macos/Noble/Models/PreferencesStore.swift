import Foundation

@MainActor
public final class PreferencesStore: ObservableObject {
    public enum Keys {
        public static let launchAtLogin = "noble.general.launchAtLogin"
        public static let defaultView = "noble.general.defaultView"
        public static let openFullWindowOnLaunch = "noble.general.openFullWindowOnLaunch"
        public static let appearance = "noble.appearance.mode"
        public static let weekStart = "noble.calendar.weekStart"
        public static let dateFormat = "noble.calendar.dateFormat"
        public static let showGregorianEquivalent = "noble.calendar.showGregorianEquivalent"
        public static let locale = "noble.localization.locale"
        public static let numerals = "noble.localization.numerals"
        public static let showTime = "noble.clock.showTime"
        public static let includeSeconds = "noble.clock.includeSeconds"
        public static let timezone = "noble.clock.timezone"
        public static let showHolidays = "noble.holidays.showHolidays"
        public static let includeIslamic = "noble.holidays.includeIslamic"
        public static let publicOnly = "noble.holidays.publicOnly"
        public static let showFasting = "noble.holidays.showFasting"
        public static let holidayLimit = "noble.holidays.limit"
        public static let menuBarShowDate = "noble.menubar.showDate"
        public static let menuBarShowClock = "noble.menubar.showClock"
        public static let menuBarShowGregorian = "noble.menubar.showGregorian"
        public static let menuBarCompact = "noble.menubar.compact"
        public static let menuBarNumeralsOverride = "noble.menubar.numeralsOverride"
        public static let showEvents = "noble.events.showEvents"
        public static let remindersEnabled = "noble.reminders.enabled"
        public static let defaultReminderMinutes = "noble.reminders.defaultMinutes"
        public static let checkForUpdates = "noble.updates.checkAutomatically"
        public static let lastUpdateCheckUnix = "noble.updates.lastCheckUnix"
        public static let latestKnownVersion = "noble.updates.latestKnownVersion"
        public static let dismissedUpdateVersion = "noble.updates.dismissedVersion"
    }

    private let defaults: UserDefaults

    @Published public var launchAtLogin: Bool {
        didSet { defaults.set(launchAtLogin, forKey: Keys.launchAtLogin) }
    }
    @Published public var defaultView: DefaultCalendarView {
        didSet { defaults.set(defaultView.rawValue, forKey: Keys.defaultView) }
    }
    @Published public var openFullWindowOnLaunch: Bool {
        didSet { defaults.set(openFullWindowOnLaunch, forKey: Keys.openFullWindowOnLaunch) }
    }
    @Published public var appearance: AppAppearance {
        didSet { defaults.set(appearance.rawValue, forKey: Keys.appearance) }
    }
    @Published public var weekStart: AppWeekStart {
        didSet { defaults.set(weekStart.rawValue, forKey: Keys.weekStart) }
    }
    @Published public var dateFormat: AppDateFormat {
        didSet { defaults.set(dateFormat.rawValue, forKey: Keys.dateFormat) }
    }
    @Published public var showGregorianEquivalent: Bool {
        didSet { defaults.set(showGregorianEquivalent, forKey: Keys.showGregorianEquivalent) }
    }
    @Published public var locale: AppLocale {
        didSet { defaults.set(locale.rawValue, forKey: Keys.locale) }
    }
    @Published public var numerals: AppNumeralSystem {
        didSet { defaults.set(numerals.rawValue, forKey: Keys.numerals) }
    }
    @Published public var showTime: Bool {
        didSet { defaults.set(showTime, forKey: Keys.showTime) }
    }
    @Published public var includeSeconds: Bool {
        didSet { defaults.set(includeSeconds, forKey: Keys.includeSeconds) }
    }
    @Published public var timezone: String {
        didSet {
            let trimmed = timezone.trimmingCharacters(in: .whitespacesAndNewlines)
            if trimmed != timezone {
                timezone = trimmed
                return
            }
            defaults.set(trimmed.isEmpty ? "system" : trimmed, forKey: Keys.timezone)
        }
    }
    @Published public var showHolidays: Bool {
        didSet { defaults.set(showHolidays, forKey: Keys.showHolidays) }
    }
    @Published public var includeIslamic: Bool {
        didSet { defaults.set(includeIslamic, forKey: Keys.includeIslamic) }
    }
    @Published public var publicOnly: Bool {
        didSet { defaults.set(publicOnly, forKey: Keys.publicOnly) }
    }
    @Published public var showFasting: Bool {
        didSet { defaults.set(showFasting, forKey: Keys.showFasting) }
    }
    @Published public var holidayLimit: Int {
        didSet {
            let clamped = min(max(holidayLimit, 1), 100)
            if clamped != holidayLimit {
                holidayLimit = clamped
                return
            }
            defaults.set(clamped, forKey: Keys.holidayLimit)
        }
    }
    @Published public var menuBarShowDate: Bool {
        didSet { defaults.set(menuBarShowDate, forKey: Keys.menuBarShowDate) }
    }
    @Published public var menuBarShowClock: Bool {
        didSet { defaults.set(menuBarShowClock, forKey: Keys.menuBarShowClock) }
    }
    @Published public var menuBarShowGregorian: Bool {
        didSet { defaults.set(menuBarShowGregorian, forKey: Keys.menuBarShowGregorian) }
    }
    @Published public var menuBarCompact: Bool {
        didSet { defaults.set(menuBarCompact, forKey: Keys.menuBarCompact) }
    }
    @Published public var menuBarNumeralsOverride: MenuBarNumeralsOverride {
        didSet { defaults.set(menuBarNumeralsOverride.rawValue, forKey: Keys.menuBarNumeralsOverride) }
    }
    @Published public var showEvents: Bool {
        didSet { defaults.set(showEvents, forKey: Keys.showEvents) }
    }
    @Published public var remindersEnabled: Bool {
        didSet { defaults.set(remindersEnabled, forKey: Keys.remindersEnabled) }
    }
    @Published public var defaultReminderMinutes: Int {
        didSet {
            let clamped = min(max(defaultReminderMinutes, 0), 43_200)
            if clamped != defaultReminderMinutes {
                defaultReminderMinutes = clamped
                return
            }
            defaults.set(clamped, forKey: Keys.defaultReminderMinutes)
        }
    }
    @Published public var checkForUpdates: Bool {
        didSet { defaults.set(checkForUpdates, forKey: Keys.checkForUpdates) }
    }
    @Published public var lastUpdateCheckUnix: Double {
        didSet { defaults.set(lastUpdateCheckUnix, forKey: Keys.lastUpdateCheckUnix) }
    }
    @Published public var latestKnownVersion: String {
        didSet { defaults.set(latestKnownVersion, forKey: Keys.latestKnownVersion) }
    }
    @Published public var dismissedUpdateVersion: String {
        didSet { defaults.set(dismissedUpdateVersion, forKey: Keys.dismissedUpdateVersion) }
    }

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults

        self.launchAtLogin = defaults.object(forKey: Keys.launchAtLogin) as? Bool ?? false
        self.defaultView = defaults.string(forKey: Keys.defaultView)
            .flatMap(DefaultCalendarView.init(rawValue:)) ?? .menuBarPopover
        self.openFullWindowOnLaunch = defaults.object(forKey: Keys.openFullWindowOnLaunch) as? Bool ?? false
        self.appearance = defaults.string(forKey: Keys.appearance)
            .flatMap(AppAppearance.init(rawValue:)) ?? .system
        self.weekStart = defaults.string(forKey: Keys.weekStart)
            .flatMap(AppWeekStart.init(rawValue:)) ?? .sunday
        self.dateFormat = defaults.string(forKey: Keys.dateFormat)
            .flatMap(AppDateFormat.init(rawValue:)) ?? .long
        self.showGregorianEquivalent = defaults.object(forKey: Keys.showGregorianEquivalent) as? Bool ?? true
        self.locale = defaults.string(forKey: Keys.locale)
            .flatMap(AppLocale.init(rawValue:)) ?? .am
        self.numerals = defaults.string(forKey: Keys.numerals)
            .flatMap(AppNumeralSystem.init(rawValue:)) ?? .geez
        self.showTime = defaults.object(forKey: Keys.showTime) as? Bool ?? false
        self.includeSeconds = defaults.object(forKey: Keys.includeSeconds) as? Bool ?? false
        let storedTz = defaults.string(forKey: Keys.timezone)?.trimmingCharacters(in: .whitespacesAndNewlines)
        self.timezone = (storedTz?.isEmpty == false) ? storedTz! : "system"
        self.showHolidays = defaults.object(forKey: Keys.showHolidays) as? Bool ?? true
        self.includeIslamic = defaults.object(forKey: Keys.includeIslamic) as? Bool ?? true
        self.publicOnly = defaults.object(forKey: Keys.publicOnly) as? Bool ?? false
        self.showFasting = defaults.object(forKey: Keys.showFasting) as? Bool ?? true
        let storedLimit = defaults.object(forKey: Keys.holidayLimit) as? Int ?? 5
        self.holidayLimit = min(max(storedLimit, 1), 100)
        self.menuBarShowDate = defaults.object(forKey: Keys.menuBarShowDate) as? Bool ?? true
        self.menuBarShowClock = defaults.object(forKey: Keys.menuBarShowClock) as? Bool ?? false
        self.menuBarShowGregorian = defaults.object(forKey: Keys.menuBarShowGregorian) as? Bool ?? false
        self.menuBarCompact = defaults.object(forKey: Keys.menuBarCompact) as? Bool ?? false
        self.menuBarNumeralsOverride = defaults.string(forKey: Keys.menuBarNumeralsOverride)
            .flatMap(MenuBarNumeralsOverride.init(rawValue:)) ?? .followCalendar
        self.showEvents = defaults.object(forKey: Keys.showEvents) as? Bool ?? true
        self.remindersEnabled = defaults.object(forKey: Keys.remindersEnabled) as? Bool ?? true
        let storedDefaultRem = defaults.object(forKey: Keys.defaultReminderMinutes) as? Int ?? 15
        self.defaultReminderMinutes = min(max(storedDefaultRem, 0), 43_200)
        self.checkForUpdates = defaults.object(forKey: Keys.checkForUpdates) as? Bool ?? true
        self.lastUpdateCheckUnix = defaults.double(forKey: Keys.lastUpdateCheckUnix)
        self.latestKnownVersion = defaults.string(forKey: Keys.latestKnownVersion) ?? ""
        self.dismissedUpdateVersion = defaults.string(forKey: Keys.dismissedUpdateVersion) ?? ""
    }

    public var effectiveTimezone: String {
        let trimmed = timezone.trimmingCharacters(in: .whitespacesAndNewlines)
        return trimmed.isEmpty ? "system" : trimmed
    }

    public var isTimezoneValid: Bool {
        let tz = effectiveTimezone
        return tz.caseInsensitiveCompare("system") == .orderedSame
            || tz.caseInsensitiveCompare("local") == .orderedSame
            || TimeZone(identifier: tz) != nil
    }

    public var effectiveMenuBarNumerals: AppNumeralSystem {
        menuBarNumeralsOverride.resolved(with: numerals)
    }

    public func validateConfiguration() throws {
        guard (1...100).contains(holidayLimit) else {
            throw NobleClientError.invalidConfiguration("Holiday limit must be between 1 and 100.")
        }
        guard isTimezoneValid else {
            throw NobleClientError.invalidConfiguration(
                "Unknown timezone '\(effectiveTimezone)'. Use 'system' or a valid IANA name such as Africa/Addis_Ababa."
            )
        }
    }

    public func restoreDefaults() {
        launchAtLogin = false
        defaultView = .menuBarPopover
        openFullWindowOnLaunch = false
        appearance = .system
        weekStart = .sunday
        dateFormat = .long
        showGregorianEquivalent = true
        locale = .am
        numerals = .geez
        showTime = false
        includeSeconds = false
        timezone = "system"
        showHolidays = true
        includeIslamic = true
        publicOnly = false
        showFasting = true
        holidayLimit = 5
        menuBarShowDate = true
        menuBarShowClock = false
        menuBarShowGregorian = false
        menuBarCompact = false
        menuBarNumeralsOverride = .followCalendar
        showEvents = true
        remindersEnabled = true
        defaultReminderMinutes = 15
        checkForUpdates = true
        dismissedUpdateVersion = ""
    }
}
