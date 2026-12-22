import CNobleFFI
import Foundation

public struct NobleEngineClient: Sendable {
    public static let expectedSchemaVersion: UInt32 = 1

    public init() {}

    public func ffiVersion() -> String {
        guard let ptr = noble_ffi_version() else {
            return "noble-ffi unknown"
        }
        return String(cString: ptr)
    }

    public func schemaVersion() -> UInt32 {
        noble_ffi_schema_version()
    }

    public func execute<T: Decodable & Sendable>(
        _ request: FfiRequestPayload,
        as responseType: T.Type
    ) async throws -> T {
        let encoder = JSONEncoder()
        let payloadData = try encoder.encode(request)
        guard let requestString = String(data: payloadData, encoding: .utf8) else {
            throw NobleClientError.invalidConfiguration("Failed to encode request as UTF-8.")
        }

        return try await Task.detached(priority: .userInitiated) {
            try Self.executeSynchronously(requestJSON: requestString, as: responseType)
        }.value
    }

    public static func executeSynchronously<T: Decodable>(
        requestJSON: String,
        as _: T.Type
    ) throws -> T {
        let schema = noble_ffi_schema_version()
        guard schema == expectedSchemaVersion else {
            throw NobleClientError.incompatibleSchema(
                expected: expectedSchemaVersion,
                actual: schema
            )
        }

        let responseString: String = try requestJSON.withCString { cStr in
            guard let rawPtr = noble_execute_json(cStr) else {
                throw NobleClientError.malformedResponse("FFI returned NULL pointer.")
            }
            defer { noble_free_string(rawPtr) }
            return String(cString: rawPtr)
        }

        guard let data = responseString.data(using: .utf8) else {
            throw NobleClientError.malformedResponse("Response was not valid UTF-8.")
        }

        let decoder = JSONDecoder()
        let envelope: FfiResponseEnvelope<T>
        do {
            envelope = try decoder.decode(FfiResponseEnvelope<T>.self, from: data)
        } catch {
            throw NobleClientError.malformedResponse(error.localizedDescription)
        }

        guard envelope.schemaVersion == expectedSchemaVersion else {
            throw NobleClientError.incompatibleSchema(
                expected: expectedSchemaVersion,
                actual: envelope.schemaVersion
            )
        }

        if envelope.ok, let result = envelope.data {
            return result
        }

        if let err = envelope.error {
            throw NobleClientError.rustError(code: err.code, message: err.message)
        }

        throw NobleClientError.malformedResponse("Missing data or error payload.")
    }

    public func fetchToday(
        locale: AppLocale,
        numerals: AppNumeralSystem,
        dateFormat: AppDateFormat,
        weekStart: AppWeekStart,
        timezone: String,
        showTime: Bool,
        includeSeconds: Bool,
        showHolidays: Bool,
        includeIslamic: Bool,
        publicOnly: Bool,
        holidayLimit: Int
    ) async throws -> DateReport {
        var req = FfiRequestPayload(operation: "get_today")
        req.locale = locale.rawValue
        req.numerals = numerals.rawValue
        req.dateFormat = dateFormat.rawValue
        req.weekStart = weekStart.rawValue
        req.timezone = timezone
        req.showTime = showTime
        req.includeSeconds = includeSeconds
        req.showHolidays = showHolidays
        req.includeIslamic = includeIslamic
        req.publicOnly = publicOnly
        req.holidayLimit = holidayLimit
        return try await execute(req, as: DateReport.self)
    }

    public func fetchMonth(
        year: Int?,
        month: Int?,
        locale: AppLocale,
        numerals: AppNumeralSystem,
        dateFormat: AppDateFormat,
        weekStart: AppWeekStart,
        timezone: String,
        showHolidays: Bool,
        includeIslamic: Bool,
        publicOnly: Bool
    ) async throws -> MonthCalendar {
        var req = FfiRequestPayload(operation: "get_month")
        req.year = year
        req.month = month
        req.locale = locale.rawValue
        req.numerals = numerals.rawValue
        req.dateFormat = dateFormat.rawValue
        req.weekStart = weekStart.rawValue
        req.timezone = timezone
        req.showHolidays = showHolidays
        req.includeIslamic = includeIslamic
        req.publicOnly = publicOnly
        return try await execute(req, as: MonthCalendar.self)
    }

    public func fetchCapabilities() async throws -> EngineCapabilities {
        try await execute(FfiRequestPayload(operation: "get_capabilities"), as: EngineCapabilities.self)
    }

    public static func formatMenuBarTitle(
        from report: DateReport,
        showDate: Bool,
        showClock: Bool,
        showGregorian: Bool,
        compact: Bool
    ) -> String {
        var segments: [String] = []

        if showDate {
            if compact {
                segments.append("\(report.monthName) \(report.dayFormatted)")
            } else {
                segments.append(report.ethiopianFormatted)
            }
        }

        if showClock, let time = report.time {
            segments.append(time.formatted)
        }

        if showGregorian {
            segments.append(compact ? report.gregorianShort : report.gregorian)
        }

        if segments.isEmpty {
            return "\(report.monthName) \(report.dayFormatted)"
        }

        return segments.joined(separator: " • ")
    }

    public func listEvents(
        filter: EventFilterOption = .all,
        search: String? = nil,
        timezone: String = "system",
        storePath: String? = nil
    ) async throws -> EventListResult {
        var req = FfiRequestPayload(operation: "list_events")
        req.filter = filter.rawValue
        req.search = search
        req.timezone = timezone
        req.storePath = storePath
        return try await execute(req, as: EventListResult.self)
    }

    public func createEvent(
        title: String,
        description: String,
        startDate: String,
        startTime: String?,
        durationMinutes: Int?,
        recurrence: RecurrenceRulePayload?,
        reminders: [ReminderOffsetPayload],
        remindersEnabled: Bool,
        storePath: String? = nil
    ) async throws -> EventMutationResult {
        var req = FfiRequestPayload(operation: "create_event")
        req.title = title
        req.description = description
        req.startDate = startDate
        req.startTime = startTime
        req.durationMinutes = durationMinutes
        req.recurrence = recurrence
        req.reminders = reminders
        req.remindersEnabled = remindersEnabled
        req.storePath = storePath
        return try await execute(req, as: EventMutationResult.self)
    }

    public func updateEvent(
        eventId: String,
        title: String?,
        description: String?,
        startDate: String?,
        startTime: String?,
        durationMinutes: Int?,
        recurrence: RecurrenceRulePayload?,
        reminders: [ReminderOffsetPayload]?,
        remindersEnabled: Bool?,
        storePath: String? = nil
    ) async throws -> EventMutationResult {
        var req = FfiRequestPayload(operation: "update_event")
        req.eventId = eventId
        req.title = title
        req.description = description
        req.startDate = startDate
        req.startTime = startTime
        req.durationMinutes = durationMinutes
        req.recurrence = recurrence
        req.reminders = reminders
        req.remindersEnabled = remindersEnabled
        req.storePath = storePath
        return try await execute(req, as: EventMutationResult.self)
    }

    public func deleteEvent(
        eventId: String,
        storePath: String? = nil
    ) async throws -> DeleteEventResult {
        var req = FfiRequestPayload(operation: "delete_event")
        req.eventId = eventId
        req.storePath = storePath
        return try await execute(req, as: DeleteEventResult.self)
    }

    public func setReminderSettings(
        remindersEnabled: Bool,
        defaultReminderMinutes: Int,
        storePath: String? = nil
    ) async throws {
        var req = FfiRequestPayload(operation: "set_reminder_settings")
        req.remindersEnabled = remindersEnabled
        req.defaultReminderMinutes = defaultReminderMinutes
        req.storePath = storePath
        let _: EmptyAck = try await execute(req, as: EmptyAck.self)
    }

    public func fetchUpcomingReminders(
        timezone: String = "system",
        horizonDays: Int = 30,
        limit: Int = 60,
        storePath: String? = nil
    ) async throws -> UpcomingRemindersResult {
        var req = FfiRequestPayload(operation: "get_upcoming_reminders")
        req.timezone = timezone
        req.horizonDays = horizonDays
        req.limit = limit
        req.storePath = storePath
        return try await execute(req, as: UpcomingRemindersResult.self)
    }
}

private struct EmptyAck: Decodable {}
