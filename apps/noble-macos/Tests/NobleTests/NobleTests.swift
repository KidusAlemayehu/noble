import XCTest
@testable import NobleAppCore

@MainActor
final class NobleTests: XCTestCase {
    func testFFIVersionAndSchemaMatch() {
        let client = NobleEngineClient()
        XCTAssertEqual(client.schemaVersion(), 1)
        XCTAssertTrue(client.ffiVersion().hasPrefix("noble-ffi "))
    }

    func testFetchTodayInAmharicAndEnglishWithTimezone() async throws {
        let client = NobleEngineClient()
        let amReport = try await client.fetchToday(
            locale: .am,
            numerals: .geez,
            dateFormat: .long,
            weekStart: .sunday,
            timezone: "Africa/Addis_Ababa",
            showTime: true,
            includeSeconds: false,
            showHolidays: true,
            includeIslamic: true,
            publicOnly: false,
            holidayLimit: 5
        )
        XCTAssertEqual(amReport.schemaVersion, 1)
        XCTAssertFalse(amReport.monthName.isEmpty)
        XCTAssertFalse(amReport.dayFormatted.isEmpty)
        XCTAssertEqual(amReport.time?.timezone, "Africa/Addis_Ababa")

        let enReport = try await client.fetchToday(
            locale: .en,
            numerals: .arabic,
            dateFormat: .medium,
            weekStart: .monday,
            timezone: "Africa/Addis_Ababa",
            showTime: true,
            includeSeconds: true,
            showHolidays: true,
            includeIslamic: false,
            publicOnly: true,
            holidayLimit: 3
        )
        XCTAssertEqual(enReport.ethiopian, amReport.ethiopian)
        XCTAssertNotEqual(enReport.ethiopianFormatted, amReport.ethiopianFormatted)
    }

    func testFetchPagumeLeapAndNonLeapMonths() async throws {
        let client = NobleEngineClient()

        let leapPagume = try await client.fetchMonth(
            year: 2019,
            month: 13,
            locale: .en,
            numerals: .arabic,
            dateFormat: .long,
            weekStart: .sunday,
            timezone: "system",
            showHolidays: true,
            includeIslamic: true,
            publicOnly: false
        )
        XCTAssertEqual(leapPagume.daysInMonth, 6)
        XCTAssertTrue(leapPagume.isLeapYear)
        XCTAssertEqual(leapPagume.days.count, 6)

        let regularPagume = try await client.fetchMonth(
            year: 2018,
            month: 13,
            locale: .am,
            numerals: .geez,
            dateFormat: .long,
            weekStart: .monday,
            timezone: "system",
            showHolidays: true,
            includeIslamic: true,
            publicOnly: false
        )
        XCTAssertEqual(regularPagume.daysInMonth, 5)
        XCTAssertFalse(regularPagume.isLeapYear)
        XCTAssertEqual(regularPagume.days.count, 5)
    }

    func testInvalidDateAndSchemaErrorsDecodeCleanly() async {
        let client = NobleEngineClient()
        var req = FfiRequestPayload(operation: "convert_date")
        req.date = "2018-13-06"
        req.from = "ethiopian"

        do {
            let _: ConvertResult = try await client.execute(req, as: ConvertResult.self)
            XCTFail("Expected invalid_date error for 2018-13-06")
        } catch let error as NobleClientError {
            if case let .rustError(code, _) = error {
                XCTAssertEqual(code, "invalid_date")
            } else {
                XCTFail("Unexpected error variant: \(error)")
            }
        } catch {
            XCTFail("Unexpected error type: \(error)")
        }
    }

    func testPreferencesPersistenceAndValidation() throws {
        let suiteName = "et.iamkidus.noble.tests.\(UUID().uuidString)"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: suiteName))
        defer { defaults.removePersistentDomain(forName: suiteName) }

        let store = PreferencesStore(defaults: defaults)
        store.locale = .en
        store.numerals = .arabic
        store.holidayLimit = 200
        XCTAssertEqual(store.holidayLimit, 100)

        store.timezone = "Africa/Addis_Ababa"
        try store.validateConfiguration()

        store.timezone = "Invalid/Timezone_Name"
        XCTAssertFalse(store.isTimezoneValid)
        XCTAssertThrowsError(try store.validateConfiguration())

        let reloaded = PreferencesStore(defaults: defaults)
        XCTAssertEqual(reloaded.locale, .en)
        XCTAssertEqual(reloaded.numerals, .arabic)
        XCTAssertEqual(reloaded.holidayLimit, 100)

        reloaded.restoreDefaults()
        XCTAssertEqual(reloaded.locale, .am)
        XCTAssertEqual(reloaded.numerals, .geez)
        XCTAssertEqual(reloaded.timezone, "system")
    }

    func testMenuBarTitleFormatting() async throws {
        let client = NobleEngineClient()
        let report = try await client.fetchToday(
            locale: .en,
            numerals: .arabic,
            dateFormat: .long,
            weekStart: .sunday,
            timezone: "Africa/Addis_Ababa",
            showTime: true,
            includeSeconds: false,
            showHolidays: false,
            includeIslamic: false,
            publicOnly: false,
            holidayLimit: 1
        )

        let compact = NobleEngineClient.formatMenuBarTitle(
            from: report,
            showDate: true,
            showClock: false,
            showGregorian: true,
            compact: true
        )
        XCTAssertEqual(compact, "\(report.monthName) \(report.dayFormatted) • \(report.gregorianShort)")
    }

    func testEventCrudAndUpcomingRemindersViaFFI() async throws {
        let client = NobleEngineClient()
        let tempStore = FileManager.default.temporaryDirectory
            .appendingPathComponent("noble_swift_test_\(UUID().uuidString).json")
            .path
        defer { try? FileManager.default.removeItem(atPath: tempStore) }

        let created = try await client.createEvent(
            title: "SwiftUI Integration Sync",
            description: "Check recurrence",
            startDate: "2019-04-15",
            startTime: "10:00",
            durationMinutes: 45,
            recurrence: RecurrenceRulePayload(
                frequency: "weekly",
                interval: 1,
                endType: "count",
                count: 3
            ),
            reminders: [.minutesBefore(15)],
            remindersEnabled: true,
            storePath: tempStore
        )
        XCTAssertEqual(created.event.title, "SwiftUI Integration Sync")

        let listed = try await client.listEvents(filter: .recurring, storePath: tempStore)
        XCTAssertEqual(listed.events.count, 1)

        try await client.setReminderSettings(
            remindersEnabled: true,
            defaultReminderMinutes: 30,
            storePath: tempStore
        )
        let upcoming = try await client.fetchUpcomingReminders(
            timezone: "Africa/Addis_Ababa",
            horizonDays: 365,
            limit: 10,
            storePath: tempStore
        )
        XCTAssertEqual(upcoming.schemaVersion, 1)

        let deleted = try await client.deleteEvent(eventId: created.event.id, storePath: tempStore)
        XCTAssertTrue(deleted.deleted)
    }

    func testUpdateCheckerSemverAndDismissal() {
        XCTAssertTrue(UpdateCheckerService.isUpdateAvailable(current: "0.2.0", latest: "v0.3.0"))
        XCTAssertFalse(UpdateCheckerService.isUpdateAvailable(current: "0.3.0", latest: "v0.2.9"))
        XCTAssertFalse(
            UpdateCheckerService.isUpdateAvailable(
                current: "0.2.0",
                latest: "0.3.0",
                dismissed: "v0.3.0"
            )
        )
    }
}
