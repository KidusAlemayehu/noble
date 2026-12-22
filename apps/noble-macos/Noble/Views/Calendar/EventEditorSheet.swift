import SwiftUI

public struct EventEditorSheet: View {
    public let existing: StoredEventItem?
    public let defaultEthiopianDate: String
    public let defaultReminderMinutes: Int
    public let onSave: (
        _ title: String,
        _ description: String,
        _ startDate: String,
        _ startTime: String?,
        _ durationMinutes: Int?,
        _ recurrence: RecurrenceRulePayload?,
        _ reminders: [ReminderOffsetPayload],
        _ remindersEnabled: Bool
    ) async -> String?

    @Environment(\.dismiss) private var dismiss

    @State private var title: String
    @State private var description: String
    @State private var startDate: String
    @State private var hasTime: Bool
    @State private var startTimeText: String
    @State private var durationText: String
    @State private var frequency: RecurrenceFrequencyOption
    @State private var interval: Int
    @State private var endOption: RecurrenceEndOption
    @State private var count: Int
    @State private var untilDate: String
    @State private var remindersEnabled: Bool
    @State private var reminderMinutes: Int
    @State private var validationError: String?
    @State private var isSaving: Bool = false

    public init(
        existing: StoredEventItem?,
        defaultEthiopianDate: String,
        defaultReminderMinutes: Int,
        onSave: @escaping (
            String,
            String,
            String,
            String?,
            Int?,
            RecurrenceRulePayload?,
            [ReminderOffsetPayload],
            Bool
        ) async -> String?
    ) {
        self.existing = existing
        self.defaultEthiopianDate = defaultEthiopianDate
        self.defaultReminderMinutes = defaultReminderMinutes
        self.onSave = onSave

        _title = State(initialValue: existing?.title ?? "")
        _description = State(initialValue: existing?.description ?? "")
        _startDate = State(initialValue: existing?.startDate ?? defaultEthiopianDate)
        _hasTime = State(initialValue: existing?.startTime != nil)
        _startTimeText = State(initialValue: existing?.startTime ?? "09:00")
        _durationText = State(initialValue: existing?.durationMinutes.map(String.init) ?? "60")

        let rec = existing?.recurrence
        let initialFreq = rec.flatMap { RecurrenceFrequencyOption(rawValue: $0.frequency) } ?? .none
        _frequency = State(initialValue: initialFreq)
        _interval = State(initialValue: rec?.interval ?? 1)
        _endOption = State(initialValue: rec.flatMap { RecurrenceEndOption(rawValue: $0.endType) } ?? .never)
        _count = State(initialValue: rec?.count ?? 5)
        _untilDate = State(initialValue: rec?.untilEthiopian ?? defaultEthiopianDate)
        _remindersEnabled = State(initialValue: existing?.remindersEnabled ?? true)
        let firstMin = existing?.reminders.first(where: { $0.kind == "minutes_before" })?.minutes
        _reminderMinutes = State(initialValue: firstMin ?? defaultReminderMinutes)
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            Text(existing == nil ? "New Ethiopian Calendar Event" : "Edit Event")
                .font(.headline)

            Form {
                Section("Event") {
                    TextField("Title", text: $title)
                    TextField("Description (optional)", text: $description)
                    TextField("Ethiopian Date (YYYY-MM-DD)", text: $startDate)
                    Toggle("Specific time", isOn: $hasTime)
                    if hasTime {
                        TextField("Start Time (HH:MM)", text: $startTimeText)
                        TextField("Duration (minutes)", text: $durationText)
                    }
                }

                Section("Recurrence") {
                    Picker("Repeat", selection: $frequency) {
                        ForEach(RecurrenceFrequencyOption.allCases) { opt in
                            Text(opt.displayName).tag(opt)
                        }
                    }
                    if frequency != .none {
                        Stepper("Every \(interval)", value: $interval, in: 1...365)
                        Picker("Ends", selection: $endOption) {
                            ForEach(RecurrenceEndOption.allCases) { opt in
                                Text(opt.displayName).tag(opt)
                            }
                        }
                        if endOption == .count {
                            Stepper("Occurrences: \(count)", value: $count, in: 1...1000)
                        } else if endOption == .until {
                            TextField("End Ethiopian Date (YYYY-MM-DD)", text: $untilDate)
                        }
                    }
                }

                Section("Reminder") {
                    Toggle("Enable reminder notification", isOn: $remindersEnabled)
                    if remindersEnabled {
                        Stepper("Notify \(reminderMinutes) min before", value: $reminderMinutes, in: 0...43_200, step: 5)
                    }
                }
            }
            .formStyle(.grouped)

            if let error = validationError {
                Text(error)
                    .font(.caption)
                    .foregroundStyle(.red)
            }

            HStack {
                Spacer()
                Button("Cancel") {
                    dismiss()
                }
                .keyboardShortcut(.cancelAction)

                Button(isSaving ? "Saving..." : "Save") {
                    Task { await submit() }
                }
                .buttonStyle(.borderedProminent)
                .disabled(isSaving || title.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                .keyboardShortcut(.defaultAction)
            }
        }
        .padding(18)
        .frame(width: 440, height: 520)
    }

    private func submit() async {
        isSaving = true
        defer { isSaving = false }

        let recPayload: RecurrenceRulePayload?
        if frequency == .none {
            recPayload = nil
        } else {
            recPayload = RecurrenceRulePayload(
                frequency: frequency.rawValue,
                interval: interval,
                endType: endOption.rawValue,
                count: endOption == .count ? count : nil,
                untilEthiopian: endOption == .until ? untilDate.trimmingCharacters(in: .whitespacesAndNewlines) : nil,
                pagumePolicy: "clamp"
            )
        }

        let remList: [ReminderOffsetPayload] = remindersEnabled
            ? [.minutesBefore(reminderMinutes)]
            : []

        let timeVal = hasTime ? startTimeText.trimmingCharacters(in: .whitespacesAndNewlines) : nil
        let durVal = hasTime ? Int(durationText.trimmingCharacters(in: .whitespacesAndNewlines)) : nil

        if let err = await onSave(
            title.trimmingCharacters(in: .whitespacesAndNewlines),
            description.trimmingCharacters(in: .whitespacesAndNewlines),
            startDate.trimmingCharacters(in: .whitespacesAndNewlines),
            timeVal,
            durVal,
            recPayload,
            remList,
            remindersEnabled
        ) {
            validationError = err
        } else {
            dismiss()
        }
    }
}
