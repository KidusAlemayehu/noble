import SwiftUI

public struct SettingsView: View {
    @ObservedObject public var preferences: PreferencesStore
    @ObservedObject public var launchService: LaunchAtLoginService
    @ObservedObject public var notificationScheduler: ReminderNotificationScheduler
    public let onAppearanceChange: (AppAppearance) -> Void
    public let onSyncNotifications: () -> Void
    public let onCheckUpdates: () -> Void
    public let updateStatusMessage: String

    public init(
        preferences: PreferencesStore,
        launchService: LaunchAtLoginService,
        notificationScheduler: ReminderNotificationScheduler,
        onAppearanceChange: @escaping (AppAppearance) -> Void,
        onSyncNotifications: @escaping () -> Void,
        onCheckUpdates: @escaping () -> Void = {},
        updateStatusMessage: String = ""
    ) {
        self.preferences = preferences
        self.launchService = launchService
        self.notificationScheduler = notificationScheduler
        self.onAppearanceChange = onAppearanceChange
        self.onSyncNotifications = onSyncNotifications
        self.onCheckUpdates = onCheckUpdates
        self.updateStatusMessage = updateStatusMessage
    }

    public var body: some View {
        TabView {
            generalTab
                .tabItem {
                    Label("General", systemImage: "gearshape")
                }

            calendarTab
                .tabItem {
                    Label("Calendar", systemImage: "calendar")
                }

            clockAndHolidaysTab
                .tabItem {
                    Label("Clock & Holidays", systemImage: "clock")
                }

            menuBarTab
                .tabItem {
                    Label("Menu Bar", systemImage: "menubar.rectangle")
                }
        }
        .frame(width: 480, height: 390)
        .onChange(of: preferences.appearance) { newMode in
            onAppearanceChange(newMode)
        }
    }

    private var generalTab: some View {
        Form {
            Section("Startup & Windows") {
                Toggle("Launch Noble at login", isOn: Binding(
                    get: { preferences.launchAtLogin },
                    set: { desired in
                        preferences.launchAtLogin = desired
                        _ = launchService.setEnabled(desired)
                    }
                ))
                if !launchService.statusDescription.isEmpty {
                    Text(launchService.statusDescription)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }

                Picker("Default view", selection: $preferences.defaultView) {
                    ForEach(DefaultCalendarView.allCases) { view in
                        Text(view.displayName).tag(view)
                    }
                }

                Toggle("Open full calendar window on launch", isOn: $preferences.openFullWindowOnLaunch)
            }

            Section("Appearance") {
                Picker("Theme", selection: $preferences.appearance) {
                    ForEach(AppAppearance.allCases) { mode in
                        Text(mode.displayName).tag(mode)
                    }
                }
            }

            Section("Updates") {
                Toggle("Check for updates automatically", isOn: $preferences.checkForUpdates)
                HStack {
                    Button("Check for Updates") {
                        onCheckUpdates()
                    }
                    if !updateStatusMessage.isEmpty {
                        Text(updateStatusMessage)
                            .font(.caption)
                            .foregroundStyle(.secondary)
                    }
                }
            }

            Section {
                HStack {
                    Spacer()
                    Button("Restore Defaults") {
                        preferences.restoreDefaults()
                        onAppearanceChange(preferences.appearance)
                    }
                }
            }
        }
        .formStyle(.grouped)
    }

    private var calendarTab: some View {
        Form {
            Section("Localization & Numerals") {
                Picker("Language", selection: $preferences.locale) {
                    ForEach(AppLocale.allCases) { loc in
                        Text(loc.displayName).tag(loc)
                    }
                }

                Picker("Numerals", selection: $preferences.numerals) {
                    ForEach(AppNumeralSystem.allCases) { num in
                        Text(num.displayName).tag(num)
                    }
                }
            }

            Section("Grid & Formatting") {
                Picker("First day of week", selection: $preferences.weekStart) {
                    ForEach(AppWeekStart.allCases) { day in
                        Text(day.displayName).tag(day)
                    }
                }

                Picker("Date format", selection: $preferences.dateFormat) {
                    ForEach(AppDateFormat.allCases) { format in
                        Text(format.displayName).tag(format)
                    }
                }

                Toggle("Show Gregorian equivalents", isOn: $preferences.showGregorianEquivalent)
            }
        }
        .formStyle(.grouped)
    }

    private var clockAndHolidaysTab: some View {
        Form {
            Section("Ethiopian 12-Hour Clock") {
                Toggle("Show Ethiopian clock in calendar", isOn: $preferences.showTime)
                Toggle("Include seconds", isOn: $preferences.includeSeconds)
                    .disabled(!preferences.showTime && !preferences.menuBarShowClock)

                TextField("Timezone (system or IANA)", text: $preferences.timezone)
                if !preferences.isTimezoneValid {
                    Text("Unrecognized timezone identifier.")
                        .font(.caption)
                        .foregroundStyle(.red)
                } else {
                    Text("Default is `system`, or enter e.g. `Africa/Addis_Ababa`.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
            }

            Section("Events & Reminders") {
                Toggle("Show personal events in calendar", isOn: $preferences.showEvents)
                Toggle("Enable reminder notifications", isOn: $preferences.remindersEnabled)
                Stepper(
                    "Default reminder: \(preferences.defaultReminderMinutes) min",
                    value: $preferences.defaultReminderMinutes,
                    in: 0...43_200,
                    step: 5
                )
                HStack {
                    Text("Notification permission: \(notificationScheduler.authorizationSummary)")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                    Spacer()
                    Button("Allow Notifications") {
                        Task {
                            _ = await notificationScheduler.requestAuthorization()
                            onSyncNotifications()
                        }
                    }
                    .font(.caption)
                }
            }

            Section("Holidays & Fasting") {
                Toggle("Show holidays", isOn: $preferences.showHolidays)
                Toggle("Show active fasting periods", isOn: $preferences.showFasting)
                Toggle("Public holidays only", isOn: $preferences.publicOnly)
                    .disabled(!preferences.showHolidays)
                Toggle("Include estimated Islamic holidays", isOn: $preferences.includeIslamic)
                    .disabled(!preferences.showHolidays || preferences.publicOnly)

                Stepper(
                    "Upcoming holidays: \(preferences.holidayLimit)",
                    value: $preferences.holidayLimit,
                    in: 1...100
                )
                .disabled(!preferences.showHolidays)
            }
        }
        .formStyle(.grouped)
    }

    private var menuBarTab: some View {
        Form {
            Section("Menu Bar Content") {
                Toggle("Show Ethiopian date", isOn: $preferences.menuBarShowDate)
                Toggle("Compact date format", isOn: $preferences.menuBarCompact)
                Toggle("Show Ethiopian clock", isOn: $preferences.menuBarShowClock)
                Toggle("Show Gregorian equivalent", isOn: $preferences.menuBarShowGregorian)

                Picker("Menu bar numerals", selection: $preferences.menuBarNumeralsOverride) {
                    ForEach(MenuBarNumeralsOverride.allCases) { mode in
                        Text(mode.displayName).tag(mode)
                    }
                }
            }
        }
        .formStyle(.grouped)
    }
}
