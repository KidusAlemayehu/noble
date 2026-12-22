import Foundation

public enum AppLocale: String, CaseIterable, Codable, Identifiable, Sendable {
    case am
    case en

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .am: return "Amharic (አማርኛ)"
        case .en: return "English"
        }
    }

    public var shortBadge: String {
        switch self {
        case .am: return "አማ"
        case .en: return "EN"
        }
    }
}

public enum AppNumeralSystem: String, CaseIterable, Codable, Identifiable, Sendable {
    case geez
    case arabic

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .geez: return "Ge'ez (፩, ፪, ፫)"
        case .arabic: return "Arabic (1, 2, 3)"
        }
    }

    public var shortBadge: String {
        switch self {
        case .geez: return "ግዕዝ"
        case .arabic: return "123"
        }
    }
}

public enum AppDateFormat: String, CaseIterable, Codable, Identifiable, Sendable {
    case short
    case medium
    case long

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .short: return "Short (Numeric)"
        case .medium: return "Medium"
        case .long: return "Long (Full Weekday & Era)"
        }
    }
}

public enum AppWeekStart: String, CaseIterable, Codable, Identifiable, Sendable {
    case sunday
    case monday

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .sunday: return "Sunday"
        case .monday: return "Monday"
        }
    }
}

public enum AppAppearance: String, CaseIterable, Codable, Identifiable, Sendable {
    case system
    case light
    case dark

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .system: return "Follow System"
        case .light: return "Light"
        case .dark: return "Dark"
        }
    }
}

public enum DefaultCalendarView: String, CaseIterable, Codable, Identifiable, Sendable {
    case menuBarPopover
    case fullWindow

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .menuBarPopover: return "Menu Bar Popover"
        case .fullWindow: return "Full Calendar Window"
        }
    }
}

public enum MenuBarNumeralsOverride: String, CaseIterable, Codable, Identifiable, Sendable {
    case followCalendar
    case geez
    case arabic

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .followCalendar: return "Match Calendar Setting"
        case .geez: return "Ge'ez (፩, ፪)"
        case .arabic: return "Arabic (1, 2)"
        }
    }

    public func resolved(with calendarNumerals: AppNumeralSystem) -> AppNumeralSystem {
        switch self {
        case .followCalendar: return calendarNumerals
        case .geez: return .geez
        case .arabic: return .arabic
        }
    }
}

public struct FfiRequestPayload: Encodable, Sendable {
    public let schemaVersion: UInt32
    public let operation: String
    public var locale: String?
    public var numerals: String?
    public var dateFormat: String?
    public var weekStart: String?
    public var timezone: String?
    public var showTime: Bool?
    public var includeSeconds: Bool?
    public var showHolidays: Bool?
    public var includeIslamic: Bool?
    public var publicOnly: Bool?
    public var holidayLimit: Int?
    public var year: Int?
    public var month: Int?
    public var date: String?
    public var calendar: String?
    public var from: String?
    public var upcomingOnly: Bool?
    public var storePath: String?
    public var eventId: String?
    public var filter: String?
    public var search: String?
    public var title: String?
    public var description: String?
    public var startDate: String?
    public var startTime: String?
    public var durationMinutes: Int?
    public var recurrence: RecurrenceRulePayload?
    public var reminders: [ReminderOffsetPayload]?
    public var remindersEnabled: Bool?
    public var defaultReminderMinutes: Int?
    public var horizonDays: Int?
    public var limit: Int?

    enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case operation
        case locale
        case numerals
        case dateFormat = "date_format"
        case weekStart = "week_start"
        case timezone
        case showTime = "show_time"
        case includeSeconds = "include_seconds"
        case showHolidays = "show_holidays"
        case includeIslamic = "include_islamic"
        case publicOnly = "public_only"
        case holidayLimit = "holiday_limit"
        case year
        case month
        case date
        case calendar
        case from
        case upcomingOnly = "upcoming_only"
        case storePath = "store_path"
        case eventId = "event_id"
        case filter
        case search
        case title
        case description
        case startDate = "start_date"
        case startTime = "start_time"
        case durationMinutes = "duration_minutes"
        case recurrence
        case reminders
        case remindersEnabled = "reminders_enabled"
        case defaultReminderMinutes = "default_reminder_minutes"
        case horizonDays = "horizon_days"
        case limit
    }

    public init(schemaVersion: UInt32 = 1, operation: String) {
        self.schemaVersion = schemaVersion
        self.operation = operation
    }
}

public struct FfiErrorDetail: Codable, Equatable, Sendable {
    public let code: String
    public let message: String
}

public struct FfiResponseEnvelope<T: Decodable>: Decodable {
    public let ok: Bool
    public let schemaVersion: UInt32
    public let data: T?
    public let error: FfiErrorDetail?

    enum CodingKeys: String, CodingKey {
        case ok
        case schemaVersion = "schema_version"
        case data
        case error
    }
}

public struct HolidayItem: Codable, Equatable, Identifiable, Sendable {
    public let name: String
    public let nameAm: String
    public let nameEn: String
    public let ethiopian: String
    public let ethiopianFormatted: String
    public let gregorian: String
    public let category: String
    public let basis: String
    public let estimated: Bool
    public let publicHoliday: Bool

    public var id: String { "\(ethiopian)-\(nameEn)" }

    enum CodingKeys: String, CodingKey {
        case name
        case nameAm = "name_am"
        case nameEn = "name_en"
        case ethiopian
        case ethiopianFormatted = "ethiopian_formatted"
        case gregorian
        case category
        case basis
        case estimated
        case publicHoliday = "public_holiday"
    }
}

public struct FastingPeriodItem: Codable, Equatable, Identifiable, Sendable {
    public let name: String
    public let nameAm: String
    public let nameEn: String
    public let start: String
    public let end: String

    public var id: String { "\(start)-\(end)-\(nameEn)" }

    enum CodingKeys: String, CodingKey {
        case name
        case nameAm = "name_am"
        case nameEn = "name_en"
        case start
        case end
    }
}

public struct EthiopianTimeInfo: Codable, Equatable, Sendable {
    public let hour: Int
    public let minute: Int
    public let second: Int
    public let periodAm: String
    public let periodEn: String
    public let formatted: String
    public let timezone: String

    enum CodingKeys: String, CodingKey {
        case hour
        case minute
        case second
        case periodAm = "period_am"
        case periodEn = "period_en"
        case formatted
        case timezone
    }
}

public struct DateReport: Codable, Equatable, Sendable {
    public let schemaVersion: UInt32
    public let panelLabel: String
    public let ethiopian: String
    public let ethiopianFormatted: String
    public let ethiopianYear: Int
    public let ethiopianMonth: Int
    public let ethiopianDay: Int
    public let monthName: String
    public let dayFormatted: String
    public let gregorian: String
    public let gregorianFormatted: String
    public let gregorianShort: String
    public let weekday: String
    public let time: EthiopianTimeInfo?
    public let holidaysToday: [HolidayItem]
    public let upcomingHolidays: [HolidayItem]?
    public let fasting: [FastingPeriodItem]

    enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case panelLabel = "panel_label"
        case ethiopian
        case ethiopianFormatted = "ethiopian_formatted"
        case ethiopianYear = "ethiopian_year"
        case ethiopianMonth = "ethiopian_month"
        case ethiopianDay = "ethiopian_day"
        case monthName = "month_name"
        case dayFormatted = "day_formatted"
        case gregorian
        case gregorianFormatted = "gregorian_formatted"
        case gregorianShort = "gregorian_short"
        case weekday
        case time
        case holidaysToday = "holidays_today"
        case upcomingHolidays = "upcoming_holidays"
        case fasting
    }
}

public struct MonthDay: Codable, Equatable, Identifiable, Sendable {
    public let day: Int
    public let dayFormatted: String
    public let ethiopian: String
    public let ethiopianFormatted: String
    public let gregorian: String
    public let gregorianFormatted: String
    public let gregorianShort: String
    public let isToday: Bool
    public let holidays: [HolidayItem]
    public let fasting: [FastingPeriodItem]
    public let events: [EventOccurrenceSummary]?

    public var id: String { ethiopian }

    enum CodingKeys: String, CodingKey {
        case day
        case dayFormatted = "day_formatted"
        case ethiopian
        case ethiopianFormatted = "ethiopian_formatted"
        case gregorian
        case gregorianFormatted = "gregorian_formatted"
        case gregorianShort = "gregorian_short"
        case isToday = "is_today"
        case holidays
        case fasting
        case events
    }
}

public struct MonthCalendar: Codable, Equatable, Sendable {
    public let schemaVersion: UInt32
    public let year: Int
    public let yearFormatted: String
    public let month: Int
    public let monthName: String
    public let monthNameAm: String
    public let monthNameEn: String
    public let title: String
    public let gregorianSpan: String
    public let daysInMonth: Int
    public let isLeapYear: Bool
    public let weekStart: String
    public let weekdays: [String]
    public let leadingEmptyDays: Int
    public let prevYear: Int?
    public let prevMonth: Int?
    public let nextYear: Int
    public let nextMonth: Int
    public let today: String
    public let days: [MonthDay]
    public let holidaysInMonth: [HolidayItem]

    enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case year
        case yearFormatted = "year_formatted"
        case month
        case monthName = "month_name"
        case monthNameAm = "month_name_am"
        case monthNameEn = "month_name_en"
        case title
        case gregorianSpan = "gregorian_span"
        case daysInMonth = "days_in_month"
        case isLeapYear = "is_leap_year"
        case weekStart = "week_start"
        case weekdays
        case leadingEmptyDays = "leading_empty_days"
        case prevYear = "prev_year"
        case prevMonth = "prev_month"
        case nextYear = "next_year"
        case nextMonth = "next_month"
        case today
        case days
        case holidaysInMonth = "holidays_in_month"
    }
}

public struct ConvertResult: Codable, Equatable, Sendable {
    public let schemaVersion: UInt32
    public let direction: String
    public let ethiopian: String
    public let ethiopianFormatted: String
    public let gregorian: String
    public let gregorianFormatted: String

    enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case direction
        case ethiopian
        case ethiopianFormatted = "ethiopian_formatted"
        case gregorian
        case gregorianFormatted = "gregorian_formatted"
    }
}

public struct EngineCapabilities: Codable, Equatable, Sendable {
    public let schemaVersion: UInt32
    public let locales: [String]
    public let numerals: [String]
    public let dateFormats: [String]
    public let weekStarts: [String]
    public let operations: [String]
    public let minHolidayLimit: Int
    public let maxHolidayLimit: Int

    enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case locales
        case numerals
        case dateFormats = "date_formats"
        case weekStarts = "week_starts"
        case operations
        case minHolidayLimit = "min_holiday_limit"
        case maxHolidayLimit = "max_holiday_limit"
    }
}

public enum NobleClientError: LocalizedError, Equatable, Sendable {
    case incompatibleSchema(expected: UInt32, actual: UInt32)
    case rustError(code: String, message: String)
    case malformedResponse(String)
    case invalidConfiguration(String)

    public var errorDescription: String? {
        switch self {
        case let .incompatibleSchema(expected, actual):
            return "Incompatible Noble FFI schema version \(actual) (expected \(expected))."
        case let .rustError(code, message):
            return "\(message) (\(code))"
        case let .malformedResponse(reason):
            return "Unable to decode Noble engine response: \(reason)"
        case let .invalidConfiguration(reason):
            return reason
        }
    }
}

public enum EventFilterOption: String, CaseIterable, Identifiable, Sendable {
    case all
    case upcoming
    case past
    case recurring

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .all: return "All"
        case .upcoming: return "Upcoming"
        case .past: return "Past"
        case .recurring: return "Recurring"
        }
    }
}

public enum RecurrenceFrequencyOption: String, CaseIterable, Identifiable, Sendable {
    case none
    case daily
    case weekly
    case monthly
    case yearly

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .none: return "Does Not Repeat"
        case .daily: return "Daily"
        case .weekly: return "Weekly"
        case .monthly: return "Monthly"
        case .yearly: return "Yearly"
        }
    }
}

public enum RecurrenceEndOption: String, CaseIterable, Identifiable, Sendable {
    case never
    case count
    case until

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .never: return "Never"
        case .count: return "After Count"
        case .until: return "On Ethiopian Date"
        }
    }
}

public struct RecurrenceRulePayload: Codable, Equatable, Sendable {
    public var frequency: String
    public var interval: Int
    public var endType: String
    public var count: Int?
    public var untilEthiopian: String?
    public var pagumePolicy: String?

    enum CodingKeys: String, CodingKey {
        case frequency
        case interval
        case endType = "end_type"
        case count
        case untilEthiopian = "until_ethiopian"
        case pagumePolicy = "pagume_policy"
    }

    public init(
        frequency: String,
        interval: Int,
        endType: String,
        count: Int? = nil,
        untilEthiopian: String? = nil,
        pagumePolicy: String? = "clamp"
    ) {
        self.frequency = frequency
        self.interval = interval
        self.endType = endType
        self.count = count
        self.untilEthiopian = untilEthiopian
        self.pagumePolicy = pagumePolicy
    }
}

public struct ReminderOffsetPayload: Codable, Equatable, Hashable, Sendable {
    public var kind: String
    public var minutes: Int?
    public var date: String?
    public var time: String?

    public static func minutesBefore(_ minutes: Int) -> ReminderOffsetPayload {
        ReminderOffsetPayload(kind: "minutes_before", minutes: minutes, date: nil, time: nil)
    }

    public static func custom(date: String, time: String) -> ReminderOffsetPayload {
        ReminderOffsetPayload(kind: "custom", minutes: nil, date: date, time: time)
    }
}

public struct EventOccurrenceSummary: Codable, Equatable, Identifiable, Sendable {
    public let eventId: String
    public let title: String
    public let description: String
    public let startTime: String?
    public let durationMinutes: Int?
    public let recurring: Bool
    public let remindersEnabled: Bool

    public var id: String { "\(eventId)-\(title)-\(startTime ?? "allday")" }

    enum CodingKeys: String, CodingKey {
        case eventId = "event_id"
        case title
        case description
        case startTime = "start_time"
        case durationMinutes = "duration_minutes"
        case recurring
        case remindersEnabled = "reminders_enabled"
    }
}

public struct StoredEventItem: Codable, Equatable, Identifiable, Sendable {
    public let id: String
    public let title: String
    public let description: String
    public let startDate: String
    public let startTime: String?
    public let durationMinutes: Int?
    public let recurrence: RecurrenceRulePayload?
    public let reminders: [ReminderOffsetPayload]
    public let remindersEnabled: Bool
    public let createdAtEpoch: Int64
    public let updatedAtEpoch: Int64

    enum CodingKeys: String, CodingKey {
        case id
        case title
        case description
        case startDate = "start_date"
        case startTime = "start_time"
        case durationMinutes = "duration_minutes"
        case recurrence
        case reminders
        case remindersEnabled = "reminders_enabled"
        case createdAtEpoch = "created_at_epoch"
        case updatedAtEpoch = "updated_at_epoch"
    }
}

public struct ScheduledReminderItem: Codable, Equatable, Identifiable, Sendable {
    public let dedupKey: String
    public let eventId: String
    public let title: String
    public let description: String
    public let occurrenceEthiopian: String
    public let occurrenceGregorian: String
    public let triggerEpoch: Int64
    public let triggerIsoLocal: String
    public let minutesBefore: Int?

    public var id: String { dedupKey }

    enum CodingKeys: String, CodingKey {
        case dedupKey = "dedup_key"
        case eventId = "event_id"
        case title
        case description
        case occurrenceEthiopian = "occurrence_ethiopian"
        case occurrenceGregorian = "occurrence_gregorian"
        case triggerEpoch = "trigger_epoch"
        case triggerIsoLocal = "trigger_iso_local"
        case minutesBefore = "minutes_before"
    }
}

public struct EventListResult: Codable, Equatable, Sendable {
    public let schemaVersion: UInt32
    public let remindersEnabled: Bool
    public let defaultReminderMinutes: Int
    public let events: [StoredEventItem]

    enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case remindersEnabled = "reminders_enabled"
        case defaultReminderMinutes = "default_reminder_minutes"
        case events
    }
}

public struct EventMutationResult: Codable, Equatable, Sendable {
    public let schemaVersion: UInt32
    public let event: StoredEventItem

    enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case event
    }
}

public struct DeleteEventResult: Codable, Equatable, Sendable {
    public let schemaVersion: UInt32
    public let deleted: Bool
    public let eventId: String

    enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case deleted
        case eventId = "event_id"
    }
}

public struct UpcomingRemindersResult: Codable, Equatable, Sendable {
    public let schemaVersion: UInt32
    public let reminders: [ScheduledReminderItem]

    enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case reminders
    }
}
