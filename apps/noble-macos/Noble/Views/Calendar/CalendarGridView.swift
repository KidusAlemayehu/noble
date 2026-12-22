import SwiftUI

public struct CalendarGridView: View {
    public let month: MonthCalendar
    @Binding public var selectedDay: MonthDay?
    public let showGregorianSubLabel: Bool
    public let showHolidayIndicators: Bool
    public let showEventIndicators: Bool
    public let isCompact: Bool

    private let columns = Array(repeating: GridItem(.flexible(), spacing: 4), count: 7)

    public init(
        month: MonthCalendar,
        selectedDay: Binding<MonthDay?>,
        showGregorianSubLabel: Bool,
        showHolidayIndicators: Bool,
        showEventIndicators: Bool = true,
        isCompact: Bool
    ) {
        self.month = month
        self._selectedDay = selectedDay
        self.showGregorianSubLabel = showGregorianSubLabel
        self.showHolidayIndicators = showHolidayIndicators
        self.showEventIndicators = showEventIndicators
        self.isCompact = isCompact
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: isCompact ? 6 : 8) {
            LazyVGrid(columns: columns, spacing: 4) {
                ForEach(Array(month.weekdays.enumerated()), id: \.offset) { _, heading in
                    Text(heading)
                        .font(.caption.weight(.medium))
                        .foregroundStyle(.secondary)
                        .frame(maxWidth: .infinity)
                        .padding(.bottom, 2)
                }

                ForEach(0..<month.leadingEmptyDays, id: \.self) { _ in
                    Color.clear
                        .frame(height: isCompact ? 34 : 46)
                }

                ForEach(month.days) { day in
                    dayCell(for: day)
                }
            }
        }
    }

    @ViewBuilder
    private func dayCell(for day: MonthDay) -> some View {
        let isSelected = selectedDay?.ethiopian == day.ethiopian
        let hasHolidays = showHolidayIndicators && !day.holidays.isEmpty
        let hasEvents = showEventIndicators && !(day.events?.isEmpty ?? true)

        Button {
            selectedDay = day
        } label: {
            VStack(spacing: isCompact ? 1 : 2) {
                Text(day.dayFormatted)
                    .font(isCompact ? .callout.weight(day.isToday ? .semibold : .regular) : .body.weight(day.isToday ? .semibold : .regular))
                    .foregroundStyle(dayForegroundColor(isToday: day.isToday))

                if showGregorianSubLabel {
                    Text(day.gregorianShort)
                        .font(.system(size: isCompact ? 9 : 10))
                        .foregroundStyle(day.isToday ? Color.white.opacity(0.85) : .secondary)
                        .lineLimit(1)
                }

                HStack(spacing: 3) {
                    if hasHolidays {
                        Circle()
                            .fill(day.isToday ? Color.white : Color.accentColor)
                            .frame(width: 4, height: 4)
                    }
                    if hasEvents {
                        Circle()
                            .fill(day.isToday ? Color.white.opacity(0.9) : Color.secondary)
                            .frame(width: 4, height: 4)
                    }
                    if !hasHolidays && !hasEvents {
                        Circle()
                            .fill(Color.clear)
                            .frame(width: 4, height: 4)
                    }
                }
            }
            .frame(maxWidth: .infinity)
            .frame(height: cellHeight)
            .background(
                RoundedRectangle(cornerRadius: 6, style: .continuous)
                    .fill(cellFillColor(isToday: day.isToday, isSelected: isSelected))
            )
            .overlay(
                RoundedRectangle(cornerRadius: 6, style: .continuous)
                    .strokeBorder(
                        isSelected && !day.isToday ? Color.accentColor : Color.clear,
                        lineWidth: 1.25
                    )
            )
        }
        .buttonStyle(.plain)
        .accessibilityLabel(accessibilityText(for: day))
        .help(day.gregorianFormatted)
    }

    private var cellHeight: CGFloat {
        switch (isCompact, showGregorianSubLabel) {
        case (true, true): return 36
        case (true, false): return 28
        case (false, true): return 48
        case (false, false): return 36
        }
    }

    private func dayForegroundColor(isToday: Bool) -> Color {
        isToday ? .white : .primary
    }

    private func cellFillColor(isToday: Bool, isSelected: Bool) -> Color {
        if isToday {
            return .accentColor
        }
        if isSelected {
            return Color.accentColor.opacity(0.12)
        }
        return .clear
    }



    private func accessibilityText(for day: MonthDay) -> String {
        var parts = [day.ethiopianFormatted, day.gregorianFormatted]
        if day.isToday {
            parts.insert("Today", at: 0)
        }
        if !day.holidays.isEmpty {
            parts.append(day.holidays.map(\.name).joined(separator: ", "))
        }
        return parts.joined(separator: ", ")
    }
}
