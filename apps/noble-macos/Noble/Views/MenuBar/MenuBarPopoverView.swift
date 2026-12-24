import SwiftUI

public struct MenuBarPopoverView: View {
    @ObservedObject public var controller: NobleStateController
    @ObservedObject public var preferences: PreferencesStore
    public let onOpenCalendarWindow: () -> Void
    public let onOpenSettings: () -> Void

    public init(
        controller: NobleStateController,
        preferences: PreferencesStore,
        onOpenCalendarWindow: @escaping () -> Void,
        onOpenSettings: @escaping () -> Void
    ) {
        self.controller = controller
        self.preferences = preferences
        self.onOpenCalendarWindow = onOpenCalendarWindow
        self.onOpenSettings = onOpenSettings
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            headerSection
            Divider()

            if let error = controller.errorMessage {
                errorBanner(error)
            }

            if let month = controller.currentMonth {
                monthHeader(month)

                CalendarGridView(
                    month: month,
                    selectedDay: $controller.selectedDay,
                    showGregorianSubLabel: preferences.showGregorianEquivalent,
                    showHolidayIndicators: preferences.showHolidays,
                    showEventIndicators: preferences.showEvents,
                    isCompact: true
                )

                Divider()
                selectionDetailsSection
            } else if controller.isLoading {
                ProgressView("Loading Ethiopian calendar...")
                    .frame(maxWidth: .infinity, minHeight: 160)
            }

            Divider()
            footerActions
        }
        .padding(14)
        .frame(width: 320)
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
    private var headerSection: some View {
        HStack(alignment: .top, spacing: 10) {
            VStack(alignment: .leading, spacing: 2) {
                if let today = controller.todayReport {
                    Text(today.ethiopianFormatted)
                        .font(.headline)
                    if preferences.showGregorianEquivalent {
                        Text(today.gregorianFormatted)
                            .font(.caption)
                            .foregroundStyle(.secondary)
                    }
                    if preferences.showTime, let time = today.time {
                        Text("\(time.formatted) (\(time.timezone))")
                            .font(.caption.monospacedDigit())
                            .foregroundStyle(.secondary)
                    }
                } else {
                    Text("Noble Calendar")
                        .font(.headline)
                }
            }

            Spacer(minLength: 8)

            VStack(alignment: .trailing, spacing: 4) {
                Picker("Numerals", selection: $preferences.numerals) {
                    ForEach(AppNumeralSystem.allCases) { system in
                        Text(system.shortBadge).tag(system)
                    }
                }
                .pickerStyle(.segmented)
                .labelsHidden()
                .frame(width: 88)

                Picker("Language", selection: $preferences.locale) {
                    ForEach(AppLocale.allCases) { loc in
                        Text(loc.shortBadge).tag(loc)
                    }
                }
                .pickerStyle(.segmented)
                .labelsHidden()
                .frame(width: 88)
            }
        }
    }

    @ViewBuilder
    private func monthHeader(_ month: MonthCalendar) -> some View {
        HStack(spacing: 8) {
            Button {
                Task { await controller.goToPreviousMonth() }
            } label: {
                Image(systemName: "chevron.left")
            }
            .buttonStyle(.borderless)
            .disabled(month.prevMonth == nil)
            .accessibilityLabel("Previous month")
            .keyboardShortcut("[", modifiers: .command)

            Spacer()

            VStack(spacing: 1) {
                Text(month.title)
                    .font(.subheadline.weight(.semibold))
                if preferences.showGregorianEquivalent {
                    Text(month.gregorianSpan)
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                }
            }

            Spacer()

            Button("Today") {
                Task { await controller.goToToday() }
            }
            .buttonStyle(.borderless)
            .font(.caption.weight(.medium))
            .keyboardShortcut("t", modifiers: .command)

            Button {
                Task { await controller.goToNextMonth() }
            } label: {
                Image(systemName: "chevron.right")
            }
            .buttonStyle(.borderless)
            .accessibilityLabel("Next month")
            .keyboardShortcut("]", modifiers: .command)
        }
    }

    @ViewBuilder
    private var selectionDetailsSection: some View {
        if let selected = controller.selectedDay {
            VStack(alignment: .leading, spacing: 4) {
                Text(selected.ethiopianFormatted)
                    .font(.caption.weight(.semibold))
                if preferences.showGregorianEquivalent {
                    Text(selected.gregorianFormatted)
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                }
                if preferences.showHolidays {
                    ForEach(selected.holidays) { holiday in
                        HStack(spacing: 4) {
                            Circle()
                                .fill(Color.accentColor)
                                .frame(width: 5, height: 5)
                            Text(holiday.estimated ? "\(holiday.name) (estimated)" : holiday.name)
                                .font(.caption2)
                        }
                    }
                }
                if preferences.showFasting {
                    ForEach(selected.fasting) { fasting in
                        Text(fasting.name)
                            .font(.caption2)
                            .foregroundStyle(.secondary)
                    }
                }
                if preferences.showEvents, let events = selected.events, !events.isEmpty {
                    ForEach(events) { ev in
                        Text("• \(ev.startTime.map { $0 + " " } ?? "")\(ev.title)")
                            .font(.caption2)
                            .foregroundStyle(.primary)
                    }
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        } else if let upcoming = controller.todayReport?.upcomingHolidays,
                  preferences.showHolidays,
                  let next = upcoming.first
        {
            Text("Next: \(next.name) (\(next.ethiopianFormatted))")
                .font(.caption2)
                .foregroundStyle(.secondary)
        }
    }

    @ViewBuilder
    private var footerActions: some View {
        VStack(alignment: .leading, spacing: 8) {
            if let update = controller.availableUpdate {
                HStack(spacing: 6) {
                    Text("Update v\(update.latestVersion)")
                        .font(.caption.weight(.medium))
                    Spacer()
                    Button("Download") {
                        NSWorkspace.shared.open(update.releaseURL)
                    }
                    .buttonStyle(.borderless)
                    .font(.caption)
                    Button("Copy") {
                        NSPasteboard.general.clearContents()
                        NSPasteboard.general.setString(UpdateCheckerService.installCommand, forType: .string)
                    }
                    .buttonStyle(.borderless)
                    .font(.caption)
                    Button {
                        controller.dismissAvailableUpdate()
                    } label: {
                        Image(systemName: "xmark")
                            .font(.caption2)
                    }
                    .buttonStyle(.borderless)
                    .accessibilityLabel("Dismiss update")
                }
                .padding(.vertical, 4)
                Divider()
            }
            HStack {
            Button {
                onOpenCalendarWindow()
            } label: {
                Label("Open Calendar", systemImage: "calendar")
            }
            .buttonStyle(.borderless)

            Spacer()

            Button {
                Task { await controller.refreshAll() }
            } label: {
                Image(systemName: "arrow.clockwise")
            }
            .buttonStyle(.borderless)
            .accessibilityLabel("Refresh")
            .keyboardShortcut("r", modifiers: .command)

            Button {
                onOpenSettings()
            } label: {
                Image(systemName: "gearshape")
            }
            .buttonStyle(.borderless)
            .accessibilityLabel("Settings")
            .keyboardShortcut(",", modifiers: .command)

            Button("Quit") {
                NSApplication.shared.terminate(nil)
            }
            .buttonStyle(.borderless)
            .font(.caption)
            .foregroundStyle(.secondary)
            .keyboardShortcut("q", modifiers: .command)
        }
        .font(.caption)
        }
    }

    private func errorBanner(_ message: String) -> some View {
        Text(message)
            .font(.caption)
            .foregroundStyle(.red)
            .frame(maxWidth: .infinity, alignment: .leading)
    }
}
