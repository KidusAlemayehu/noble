import SwiftUI

public struct CalendarWindowView: View {
    @ObservedObject public var controller: NobleStateController
    @ObservedObject public var preferences: PreferencesStore
    public let onOpenSettings: () -> Void

    @State private var isCreatingEvent: Bool = false
    @State private var editingEvent: StoredEventItem?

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
                .frame(width: 290)
                .frame(maxHeight: .infinity)
        }
        .frame(minWidth: 760, minHeight: 540)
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
                Button {
                    isCreatingEvent = true
                } label: {
                    Label("New Event", systemImage: "plus")
                }
                .help("Create Event")
                .keyboardShortcut("n", modifiers: .command)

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
        .sheet(isPresented: $isCreatingEvent) {
            EventEditorSheet(
                existing: nil,
                defaultEthiopianDate: controller.selectedDay?.ethiopian ?? controller.todayReport?.ethiopian ?? "2019-01-01",
                defaultReminderMinutes: preferences.defaultReminderMinutes
            ) { title, desc, startDate, startTime, dur, rec, rems, remEnabled in
                await controller.createEvent(
                    title: title,
                    description: desc,
                    startDate: startDate,
                    startTime: startTime,
                    durationMinutes: dur,
                    recurrence: rec,
                    reminders: rems,
                    remindersEnabled: remEnabled
                )
            }
        }
        .sheet(item: $editingEvent) { item in
            EventEditorSheet(
                existing: item,
                defaultEthiopianDate: item.startDate,
                defaultReminderMinutes: preferences.defaultReminderMinutes
            ) { title, desc, startDate, startTime, dur, rec, rems, remEnabled in
                await controller.updateEvent(
                    eventId: item.id,
                    title: title,
                    description: desc,
                    startDate: startDate,
                    startTime: startTime,
                    durationMinutes: dur,
                    recurrence: rec,
                    reminders: rems,
                    remindersEnabled: remEnabled
                )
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
                    showEventIndicators: preferences.showEvents,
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
            VStack(alignment: .leading, spacing: 16) {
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

                    if preferences.showEvents {
                        Divider()
                        VStack(alignment: .leading, spacing: 6) {
                            HStack {
                                Text("Events on Day")
                                    .font(.caption.weight(.semibold))
                                    .foregroundStyle(.secondary)
                                Spacer()
                                Button {
                                    isCreatingEvent = true
                                } label: {
                                    Image(systemName: "plus")
                                }
                                .buttonStyle(.borderless)
                            }

                            let dayEvents = selected.events ?? []
                            if dayEvents.isEmpty {
                                Text("No personal events on this date.")
                                    .font(.caption)
                                    .foregroundStyle(.secondary)
                            } else {
                                ForEach(dayEvents) { ev in
                                    VStack(alignment: .leading, spacing: 2) {
                                        Text(ev.title)
                                            .font(.subheadline.weight(.medium))
                                        if let t = ev.startTime {
                                            Text(ev.recurring ? "\(t) · Recurring" : t)
                                                .font(.caption2)
                                                .foregroundStyle(.secondary)
                                        } else if ev.recurring {
                                            Text("All-day · Recurring")
                                                .font(.caption2)
                                                .foregroundStyle(.secondary)
                                        }
                                    }
                                }
                            }
                        }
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

                Divider()
                eventsManagerSection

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

    @ViewBuilder
    private var eventsManagerSection: some View {
        VStack(alignment: .leading, spacing: 8) {
            Text("Personal Events")
                .font(.caption.weight(.semibold))
                .foregroundStyle(.secondary)

            Picker("Filter", selection: $controller.eventFilter) {
                ForEach(EventFilterOption.allCases) { opt in
                    Text(opt.displayName).tag(opt)
                }
            }
            .pickerStyle(.segmented)
            .labelsHidden()
            .onChange(of: controller.eventFilter) { _ in
                Task { await controller.refreshEventsOnly() }
            }

            TextField("Search events", text: $controller.eventSearch)
                .textFieldStyle(.roundedBorder)
                .onSubmit {
                    Task { await controller.refreshEventsOnly() }
                }

            if controller.eventsList.isEmpty {
                Text("No events match this filter.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            } else {
                ForEach(controller.eventsList) { ev in
                    HStack(alignment: .top, spacing: 6) {
                        VStack(alignment: .leading, spacing: 1) {
                            Text(ev.title)
                                .font(.caption.weight(.medium))
                            Text("\(ev.startDate) \(ev.startTime ?? "")")
                                .font(.caption2)
                                .foregroundStyle(.secondary)
                        }
                        Spacer()
                        Button {
                            editingEvent = ev
                        } label: {
                            Image(systemName: "pencil")
                        }
                        .buttonStyle(.borderless)
                        .help("Edit Event")

                        Button {
                            Task { await controller.deleteEvent(id: ev.id) }
                        } label: {
                            Image(systemName: "trash")
                        }
                        .buttonStyle(.borderless)
                        .help("Delete Event")
                    }
                }
            }
        }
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
