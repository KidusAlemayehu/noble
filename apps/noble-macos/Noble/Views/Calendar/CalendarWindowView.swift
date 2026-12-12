import SwiftUI

public struct CalendarWindowView: View {
    @ObservedObject public var controller: NobleStateController
    @ObservedObject public var preferences: PreferencesStore
    public let onOpenSettings: () -> Void

    public init(
        controller: NobleStateController,
        preferences: PreferencesStore,
        onOpenSettings: @escaping () -> Void
    ) {
        self.controller = controller
        self.preferences = preferences
        self.onOpenSettings = onOpenSettings
    }

    public var body: some View {
        HStack(spacing: 0) {
            calendarPane
                .frame(maxWidth: .infinity, maxHeight: .infinity)

            Divider()

            inspectorPane
                .frame(width: 270)
                .frame(maxHeight: .infinity)
        }
        .frame(minWidth: 720, minHeight: 500)
        .toolbar {
            ToolbarItemGroup(placement: .navigation) {
                Button {
                    Task { await controller.goToPreviousMonth() }
                } label: {
                    Image(systemName: "chevron.left")
                }
                .disabled(controller.currentMonth?.prevMonth == nil)
                .help("Previous Month")
                .keyboardShortcut("[", modifiers: .command)

                Button("Today") {
                    Task { await controller.goToToday() }
                }
                .keyboardShortcut("t", modifiers: .command)

                Button {
                    Task { await controller.goToNextMonth() }
                } label: {
                    Image(systemName: "chevron.right")
                }
                .help("Next Month")
                .keyboardShortcut("]", modifiers: .command)
            }

            ToolbarItemGroup(placement: .automatic) {
                Picker("Language", selection: $preferences.locale) {
                    ForEach(AppLocale.allCases) { loc in
                        Text(loc.shortBadge).tag(loc)
                    }
                }
                .pickerStyle(.segmented)

                Picker("Numerals", selection: $preferences.numerals) {
                    ForEach(AppNumeralSystem.allCases) { system in
                        Text(system.shortBadge).tag(system)
                    }
                }
                .pickerStyle(.segmented)

                Button {
                    onOpenSettings()
                } label: {
                    Image(systemName: "gearshape")
                }
                .help("Settings")
                .keyboardShortcut(",", modifiers: .command)
            }
        }
        .onMoveCommand { direction in
            Task {
                switch direction {
                case .left: await controller.moveSelection(byDays: -1)
                case .right: await controller.moveSelection(byDays: 1)
                case .up: await controller.moveSelection(byDays: -7)
                case .down: await controller.moveSelection(byDays: 7)
                @unknown default: break
                }
            }
        }
    }

    @ViewBuilder
    private var calendarPane: some View {
        VStack(alignment: .leading, spacing: 16) {
            if let error = controller.errorMessage {
                Text(error)
                    .font(.callout)
                    .foregroundStyle(.red)
            }

            if let month = controller.currentMonth {
                HStack(alignment: .firstTextBaseline) {
                    VStack(alignment: .leading, spacing: 2) {
                        Text(month.title)
                            .font(.title2.weight(.semibold))
                        if preferences.showGregorianEquivalent {
                            Text(month.gregorianSpan)
                                .font(.subheadline)
                                .foregroundStyle(.secondary)
                        }
                    }

                    Spacer()

                    if month.month == 13 {
                        Text(month.isLeapYear ? "Pagume (6 days)" : "Pagume (5 days)")
                            .font(.caption)
                            .foregroundStyle(.secondary)
                    }
                }

                Divider()

                CalendarGridView(
                    month: month,
                    selectedDay: $controller.selectedDay,
                    showGregorianSubLabel: preferences.showGregorianEquivalent,
                    showHolidayIndicators: preferences.showHolidays,
                    isCompact: false
                )
            } else if controller.isLoading {
                ProgressView("Loading Ethiopian calendar...")
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            }

            Spacer(minLength: 0)
        }
        .padding(20)
    }

    @ViewBuilder
    private var inspectorPane: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 18) {
                if let selected = controller.selectedDay {
                    VStack(alignment: .leading, spacing: 4) {
                        Text(selected.isToday ? "Today" : "Selected Date")
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(.secondary)
                        Text(selected.ethiopianFormatted)
                            .font(.headline)
                        Text(selected.gregorianFormatted)
                            .font(.subheadline)
                            .foregroundStyle(.secondary)
                    }

                    if preferences.showTime, let time = controller.todayReport?.time, selected.isToday {
                        Divider()
                        VStack(alignment: .leading, spacing: 3) {
                            Text("Ethiopian Clock")
                                .font(.caption.weight(.semibold))
                                .foregroundStyle(.secondary)
                            Text(time.formatted)
                                .font(.subheadline.monospacedDigit())
                            Text(time.timezone)
                                .font(.caption)
                                .foregroundStyle(.secondary)
                        }
                    }

                    if preferences.showHolidays {
                        Divider()
                        VStack(alignment: .leading, spacing: 6) {
                            Text("Holidays")
                                .font(.caption.weight(.semibold))
                                .foregroundStyle(.secondary)

                            if selected.holidays.isEmpty {
                                Text("No holidays on this date.")
                                    .font(.caption)
                                    .foregroundStyle(.secondary)
                            } else {
                                ForEach(selected.holidays) { holiday in
                                    VStack(alignment: .leading, spacing: 2) {
                                        Text(holiday.name)
                                            .font(.subheadline.weight(.medium))
                                        Text(holidayDetailLabel(holiday))
                                            .font(.caption2)
                                            .foregroundStyle(.secondary)
                                    }
                                }
                            }
                        }
                    }

                    if preferences.showFasting {
                        Divider()
                        VStack(alignment: .leading, spacing: 6) {
                            Text("Fasting Period")
                                .font(.caption.weight(.semibold))
                                .foregroundStyle(.secondary)

                            if selected.fasting.isEmpty {
                                Text("No major fasting period on this date.")
                                    .font(.caption)
                                    .foregroundStyle(.secondary)
                            } else {
                                ForEach(selected.fasting) { fasting in
                                    VStack(alignment: .leading, spacing: 2) {
                                        Text(fasting.name)
                                            .font(.subheadline)
                                        Text("\(fasting.start) to \(fasting.end) EC")
                                            .font(.caption2)
                                            .foregroundStyle(.secondary)
                                    }
                                }
                            }
                        }
                    }
                }

                if preferences.showHolidays,
                   let upcoming = controller.todayReport?.upcomingHolidays,
                   !upcoming.isEmpty
                {
                    Divider()
                    VStack(alignment: .leading, spacing: 8) {
                        Text("Upcoming Holidays")
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(.secondary)

                        ForEach(upcoming) { item in
                            VStack(alignment: .leading, spacing: 1) {
                                Text(item.estimated ? "\(item.name) (Est.)" : item.name)
                                    .font(.caption.weight(.medium))
                                Text("\(item.ethiopianFormatted) · \(item.gregorian)")
                                    .font(.caption2)
                                    .foregroundStyle(.secondary)
                            }
                        }
                    }
                }
            }
            .padding(18)
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .background(Color(nsColor: .controlBackgroundColor).opacity(0.45))
    }

    private func holidayDetailLabel(_ holiday: HolidayItem) -> String {
        if holiday.estimated {
            return "Estimated lunar date (subject to moon sighting)"
        }
        if holiday.basis == "calculated" {
            return "Calculated via Bahire Hasab"
        }
        return holiday.publicHoliday ? "Fixed public holiday" : "Fixed observance"
    }
}
