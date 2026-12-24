import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import St from 'gi://St';

import {INSTALL_UPDATE_COMMAND, RELEASES_LATEST_URL} from './updateChecker.js';

/**
 * Creates a `St.BoxLayout` compatible across GNOME 45-49 without deprecated `vertical` warnings.
 */
export function makeBoxLayout(vertical, params = {}) {
    const box = new St.BoxLayout(params);
    if ('orientation' in box && Clutter.Orientation) {
        box.orientation = vertical
            ? Clutter.Orientation.VERTICAL
            : Clutter.Orientation.HORIZONTAL;
    } else {
        box.vertical = vertical;
    }
    return box;
}

function isWeekendColumn(col, weekStart) {
    if (weekStart === 'monday') {
        return col === 5 || col === 6;
    }
    return col === 0 || col === 6;
}

/**
 * Native GNOME-styled monthly calendar popup driven by Rust CLI JSON payloads.
 */
export class CalendarPopupView {
    constructor(callbacks) {
        this._callbacks = callbacks;
        this._signals = [];
        this._daySignals = [];
        this._monthData = null;
        this._todayData = null;
        this._selectedEthiopian = null;
        this._activeLocale = 'am';
        this._activeNumerals = 'geez';

        this.actor = makeBoxLayout(true, {
            style_class: 'noble-popup-root',
            x_expand: true,
        });

        // Header: weekday + prominent date on left, compact numeral/locale toggles on right
        const headerRow = makeBoxLayout(false, {
            style_class: 'noble-header-row',
            x_expand: true,
        });

        const headerTextBox = makeBoxLayout(true, {x_expand: true});
        this._headerWeekdayLabel = new St.Label({
            text: '',
            style_class: 'noble-header-weekday',
        });
        this._headerDateLabel = new St.Label({
            text: 'Loading…',
            style_class: 'noble-header-date',
        });
        this._headerSubLabel = new St.Label({
            text: '',
            style_class: 'noble-header-sub',
        });
        headerTextBox.add_child(this._headerWeekdayLabel);
        headerTextBox.add_child(this._headerDateLabel);
        headerTextBox.add_child(this._headerSubLabel);

        this._todayHeaderBtn = new St.Button({
            style_class: 'noble-today-header-btn',
            can_focus: true,
            x_expand: true,
            x_align: Clutter.ActorAlign.START,
            child: headerTextBox,
        });
        this._connect(this._todayHeaderBtn, 'clicked', () => {
            this._selectedEthiopian = null;
            this._callbacks.onNavigateToday?.();
        });

        const toggleStack = makeBoxLayout(true, {
            style_class: 'noble-toggle-stack',
            y_align: Clutter.ActorAlign.START,
            x_align: Clutter.ActorAlign.END,
        });

        const numeralsGroup = makeBoxLayout(false, {
            style_class: 'noble-toggle-group',
            x_align: Clutter.ActorAlign.END,
        });
        this._geezBtn = new St.Button({
            label: 'ግዕዝ',
            style_class: 'noble-toggle-btn noble-toggle-active',
            can_focus: true,
        });
        this._arabicBtn = new St.Button({
            label: '123',
            style_class: 'noble-toggle-btn',
            can_focus: true,
        });
        numeralsGroup.add_child(this._geezBtn);
        numeralsGroup.add_child(this._arabicBtn);

        const localeGroup = makeBoxLayout(false, {
            style_class: 'noble-toggle-group',
            x_align: Clutter.ActorAlign.END,
        });
        this._amBtn = new St.Button({
            label: 'አማ',
            style_class: 'noble-toggle-btn noble-toggle-active',
            can_focus: true,
        });
        this._enBtn = new St.Button({
            label: 'EN',
            style_class: 'noble-toggle-btn',
            can_focus: true,
        });
        localeGroup.add_child(this._amBtn);
        localeGroup.add_child(this._enBtn);

        toggleStack.add_child(numeralsGroup);
        toggleStack.add_child(localeGroup);

        headerRow.add_child(this._todayHeaderBtn);
        headerRow.add_child(toggleStack);
        this.actor.add_child(headerRow);

        this._connect(this._geezBtn, 'clicked', () => {
            if (this._activeNumerals !== 'geez') {
                this._callbacks.onSelectNumerals?.('geez');
            }
        });
        this._connect(this._arabicBtn, 'clicked', () => {
            if (this._activeNumerals !== 'arabic') {
                this._callbacks.onSelectNumerals?.('arabic');
            }
        });
        this._connect(this._amBtn, 'clicked', () => {
            if (this._activeLocale !== 'am') {
                this._callbacks.onSelectLocale?.('am');
            }
        });
        this._connect(this._enBtn, 'clicked', () => {
            if (this._activeLocale !== 'en') {
                this._callbacks.onSelectLocale?.('en');
            }
        });

        this._errorLabel = new St.Label({
            text: '',
            style_class: 'noble-error',
            visible: false,
        });
        this._errorLabel.clutter_text.line_wrap = true;
        this.actor.add_child(this._errorLabel);

        // Calendar block: clean month pager + circular day grid
        const calendarBlock = makeBoxLayout(true, {
            style_class: 'noble-calendar-block',
            x_expand: true,
        });

        const navBar = makeBoxLayout(false, {
            style_class: 'noble-nav-bar',
            x_expand: true,
        });
        this._prevBtn = new St.Button({
            style_class: 'noble-pager-btn',
            can_focus: true,
            child: new St.Icon({
                icon_name: 'go-previous-symbolic',
                icon_size: 16,
            }),
        });
        this._monthTitleBtn = new St.Button({
            label: '',
            style_class: 'noble-month-btn',
            can_focus: true,
            x_expand: true,
            x_align: Clutter.ActorAlign.CENTER,
        });
        this._nextBtn = new St.Button({
            style_class: 'noble-pager-btn',
            can_focus: true,
            child: new St.Icon({
                icon_name: 'go-next-symbolic',
                icon_size: 16,
            }),
        });

        navBar.add_child(this._prevBtn);
        navBar.add_child(this._monthTitleBtn);
        navBar.add_child(this._nextBtn);
        calendarBlock.add_child(navBar);

        this._connect(this._prevBtn, 'clicked', () => {
            if (this._monthData?.prev_year && this._monthData?.prev_month) {
                this._callbacks.onNavigateMonth?.(
                    this._monthData.prev_year,
                    this._monthData.prev_month
                );
            }
        });
        this._connect(this._nextBtn, 'clicked', () => {
            if (this._monthData?.next_year && this._monthData?.next_month) {
                this._callbacks.onNavigateMonth?.(
                    this._monthData.next_year,
                    this._monthData.next_month
                );
            }
        });
        this._connect(this._monthTitleBtn, 'clicked', () => {
            this._selectedEthiopian = null;
            this._callbacks.onNavigateToday?.();
        });

        this._gridLayout = new Clutter.GridLayout({
            column_homogeneous: true,
            column_spacing: 2,
            row_spacing: 2,
        });
        this._grid = new St.Widget({
            layout_manager: this._gridLayout,
            x_expand: true,
        });
        calendarBlock.add_child(this._grid);
        this.actor.add_child(calendarBlock);

        // Card 1: Selected Day / Today events & Gregorian equivalent (GNOME "Today" card)
        this._dayCard = makeBoxLayout(true, {
            style_class: 'noble-card',
            x_expand: true,
        });
        this._dayCardHeader = makeBoxLayout(false, {
            x_expand: true,
        });
        this._dayCardTitle = new St.Label({
            text: 'Today',
            style_class: 'noble-card-title',
            x_expand: true,
            y_align: Clutter.ActorAlign.CENTER,
        });
        this._dayCardHeader.add_child(this._dayCardTitle);
        if (this._callbacks.onOpenPreferences) {
            this._addEventBtn = new St.Button({
                style_class: 'noble-pager-btn',
                can_focus: true,
                accessible_name: 'Add event',
                y_align: Clutter.ActorAlign.CENTER,
                child: new St.Icon({
                    icon_name: 'list-add-symbolic',
                    icon_size: 14,
                }),
            });
            this._connect(this._addEventBtn, 'clicked', () => {
                this._callbacks.onOpenPreferences?.();
            });
            this._dayCardHeader.add_child(this._addEventBtn);
        }
        this._dayCardDate = new St.Label({
            text: '',
            style_class: 'noble-card-value',
        });
        this._dayCardGreg = new St.Label({
            text: '',
            style_class: 'noble-header-sub',
        });
        this._dayCardNotes = new St.Label({
            text: '',
            style_class: 'noble-card-muted',
        });
        this._dayCardNotes.clutter_text.line_wrap = true;

        this._dayCard.add_child(this._dayCardHeader);
        this._dayCard.add_child(this._dayCardDate);
        this._dayCard.add_child(this._dayCardGreg);
        this._dayCard.add_child(this._dayCardNotes);
        this.actor.add_child(this._dayCard);

        // Card 2: Upcoming Holidays card
        this._upcomingCard = makeBoxLayout(true, {
            style_class: 'noble-card',
            x_expand: true,
            visible: false,
        });
        this._upcomingHeader = new St.Label({
            text: 'Upcoming Holidays',
            style_class: 'noble-card-title',
        });
        this._upcomingList = makeBoxLayout(true, {x_expand: true});
        this._upcomingCard.add_child(this._upcomingHeader);
        this._upcomingCard.add_child(this._upcomingList);
        this.actor.add_child(this._upcomingCard);

        // Optional update banner (hidden unless a newer release is available)
        this._updateInfo = null;
        this._updateCard = makeBoxLayout(true, {
            style_class: 'noble-card',
            x_expand: true,
            visible: false,
        });
        const updateHeader = makeBoxLayout(false, {x_expand: true});
        this._updateTitleLabel = new St.Label({
            text: '',
            style_class: 'noble-card-title',
            x_expand: true,
            y_align: Clutter.ActorAlign.CENTER,
        });
        this._updateDismissBtn = new St.Button({
            style_class: 'noble-pager-btn',
            can_focus: true,
            accessible_name: 'Dismiss update notice',
            child: new St.Icon({
                icon_name: 'window-close-symbolic',
                icon_size: 13,
            }),
        });
        this._connect(this._updateDismissBtn, 'clicked', () => {
            const ver = this._updateInfo?.version;
            this._updateCard.visible = false;
            if (ver) {
                this._callbacks.onDismissUpdate?.(ver);
            }
        });
        updateHeader.add_child(this._updateTitleLabel);
        updateHeader.add_child(this._updateDismissBtn);

        const updateActions = makeBoxLayout(false, {
            style_class: 'noble-nav-bar',
            x_expand: true,
        });
        this._updateCopyLabel = new St.Label({text: 'Copy Update Command'});
        this._updateCopyBtn = new St.Button({
            style_class: 'noble-toggle-btn',
            can_focus: true,
            child: this._updateCopyLabel,
        });
        this._connect(this._updateCopyBtn, 'clicked', () => {
            St.Clipboard.get_default().set_text(
                St.ClipboardType.CLIPBOARD,
                INSTALL_UPDATE_COMMAND
            );
            this._updateCopyLabel.text = 'Copied!';
        });
        this._updateReleaseBtn = new St.Button({
            label: 'Release Notes',
            style_class: 'noble-toggle-btn',
            can_focus: true,
        });
        this._connect(this._updateReleaseBtn, 'clicked', () => {
            const url = this._updateInfo?.url ?? RELEASES_LATEST_URL;
            Gio.AppInfo.launch_default_for_uri(url, null);
        });
        updateActions.add_child(this._updateCopyBtn);
        updateActions.add_child(this._updateReleaseBtn);

        this._updateCard.add_child(updateHeader);
        this._updateCard.add_child(updateActions);
        this.actor.add_child(this._updateCard);

        // Card 3+: Action cards matching GNOME bottom pills ("Add World Clocks...")
        this._refreshCardLabel = new St.Label({
            text: 'Refresh',
            x_align: Clutter.ActorAlign.START,
            y_align: Clutter.ActorAlign.CENTER,
        });
        this._refreshCardBtn = new St.Button({
            style_class: 'noble-card-btn',
            can_focus: true,
            x_expand: true,
            x_align: Clutter.ActorAlign.FILL,
            child: this._refreshCardLabel,
        });
        this._connect(this._refreshCardBtn, 'clicked', () => {
            this._callbacks.onRefresh?.();
        });
        this.actor.add_child(this._refreshCardBtn);

        if (this._callbacks.onOpenPreferences) {
            this._prefsCardLabel = new St.Label({
                text: "Preferences",
                x_align: Clutter.ActorAlign.START,
                y_align: Clutter.ActorAlign.CENTER,
            });
            this._prefsCardBtn = new St.Button({
                style_class: "noble-card-btn",
                can_focus: true,
                x_expand: true,
                x_align: Clutter.ActorAlign.FILL,
                child: this._prefsCardLabel,
            });
            this._connect(this._prefsCardBtn, "clicked", () => {
                this._callbacks.onOpenPreferences?.();
            });
            this.actor.add_child(this._prefsCardBtn);
        }

        if (this._callbacks.hasUiApp) {
            this._openUiCardLabel = new St.Label({
                text: 'Open Noble Calendar',
                x_align: Clutter.ActorAlign.START,
                y_align: Clutter.ActorAlign.CENTER,
            });
            this._openUiCardBtn = new St.Button({
                style_class: 'noble-card-btn',
                can_focus: true,
                x_expand: true,
                x_align: Clutter.ActorAlign.FILL,
                child: this._openUiCardLabel,
            });
            this._connect(this._openUiCardBtn, 'clicked', () => {
                this._callbacks.onOpenUi?.();
            });
            this.actor.add_child(this._openUiCardBtn);
        }
    }

    _connect(actor, signal, handler) {
        const id = actor.connect(signal, handler);
        this._signals.push([actor, id]);
    }

    _clearDaySignals() {
        for (const [actor, id] of this._daySignals) {
            actor.disconnect(id);
        }
        this._daySignals = [];
    }

    setAvailableUpdate(updateInfo) {
        this._updateInfo = updateInfo ?? null;
        if (!this._updateInfo?.version) {
            this._updateCard.visible = false;
            return;
        }
        this._updateTitleLabel.text = `Update available: v${this._updateInfo.version}`;
        this._updateCopyLabel.text = 'Copy Update Command';
        this._updateCard.visible = true;
    }

    setError(message) {
        if (message) {
            this._errorLabel.text = message;
            this._errorLabel.visible = true;
        } else {
            this._errorLabel.text = '';
            this._errorLabel.visible = false;
        }
    }

    updateTodaySummary(todayData) {
        this.setError(null);
        this._todayData = todayData;
        this._activeLocale = todayData.config?.locale === 'en' ? 'en' : 'am';
        this._activeNumerals = todayData.config?.numerals === 'arabic' ? 'arabic' : 'geez';
        const isAm = this._activeLocale === 'am';
        const isArabic = this._activeNumerals === 'arabic';

        this._headerWeekdayLabel.text = todayData.weekday || '';
        const compactMonthYear = todayData.panel_label?.split(' • ')[0] || todayData.ethiopian_formatted;
        this._headerDateLabel.text = compactMonthYear;
        const gregText = todayData.gregorian_formatted || todayData.gregorian;
        this._headerSubLabel.text = todayData.time?.formatted
            ? `${gregText} • ${todayData.time.formatted}`
            : gregText;

        this._geezBtn.label = isAm ? 'ግዕዝ' : "Ge'ez";
        this._geezBtn.style_class = isArabic
            ? 'noble-toggle-btn'
            : 'noble-toggle-btn noble-toggle-active';
        this._arabicBtn.style_class = isArabic
            ? 'noble-toggle-btn noble-toggle-active'
            : 'noble-toggle-btn';
        this._amBtn.style_class = isAm
            ? 'noble-toggle-btn noble-toggle-active'
            : 'noble-toggle-btn';
        this._enBtn.style_class = isAm
            ? 'noble-toggle-btn'
            : 'noble-toggle-btn noble-toggle-active';

        this._upcomingHeader.text = isAm ? 'ቀጣይ በዓላት' : 'Upcoming Holidays';
        this._refreshCardLabel.text = isAm ? 'አድስ' : 'Refresh';
        if (this._openUiCardLabel) {
            this._openUiCardLabel.text = isAm ? 'የኖብል ቀን መቁጠሪያ ክፈት' : 'Open Noble Calendar';
        }

        if (!this._monthData) {
            this._renderDefaultTodayCard(todayData);
        }

        this._upcomingList.destroy_all_children();
        const upcoming = todayData.upcoming_holidays ?? [];
        if (todayData.config?.show_holidays && upcoming.length > 0) {
            for (const h of upcoming) {
                const tag = h.estimated ? ' [est.]' : '';
                const ethLabel = h.ethiopian_formatted || h.ethiopian;
                const row = new St.Label({
                    text: `• ${h.name} — ${ethLabel} (${h.gregorian})${tag}`,
                    style_class: 'noble-list-item',
                });
                this._upcomingList.add_child(row);
            }
            this._upcomingCard.visible = true;
        } else {
            this._upcomingCard.visible = false;
        }
    }

    _renderDefaultTodayCard(todayData) {
        const isAm = this._activeLocale === 'am';
        this._dayCardTitle.text = isAm ? 'ዛሬ' : 'Today';
        this._dayCardDate.text = todayData.ethiopian_formatted;
        this._dayCardGreg.text = todayData.gregorian_formatted || todayData.gregorian;

        const notes = [];
        for (const h of todayData.holidays_today ?? []) {
            notes.push(`• ${h.name}${h.estimated ? ' [est.]' : ''}`);
        }
        for (const f of todayData.fasting ?? []) {
            notes.push(`• ${f.name}`);
        }
        if (notes.length > 0) {
            this._dayCardNotes.style_class = 'noble-list-item';
            this._dayCardNotes.text = notes.join('\n');
        } else {
            this._dayCardNotes.style_class = 'noble-card-muted';
            this._dayCardNotes.text = isAm ? 'ምንም በዓል የለም' : 'No Holidays';
        }
    }

    updateMonthGrid(monthData) {
        this._monthData = monthData;
        this._monthTitleBtn.label = monthData.title;
        this._prevBtn.reactive = Boolean(monthData.prev_year && monthData.prev_month);
        this._prevBtn.opacity = this._prevBtn.reactive ? 255 : 80;

        if (!this._selectedEthiopian) {
            const todayEntry = monthData.days.find(d => d.is_today);
            if (todayEntry) {
                this._selectedEthiopian = todayEntry.ethiopian;
            }
        }

        this._renderGrid();
    }

    _renderGrid() {
        const monthData = this._monthData;
        if (!monthData) {
            return;
        }

        this._clearDaySignals();
        this._grid.destroy_all_children();

        for (let col = 0; col < 7; col++) {
            const hdr = new St.Label({
                text: monthData.weekdays[col],
                style_class: 'noble-weekday-hdr',
                x_expand: true,
                x_align: Clutter.ActorAlign.CENTER,
            });
            this._gridLayout.attach(hdr, col, 0, 1, 1);
        }

        let matchedSelected = null;
        const lead = monthData.leading_empty_days;
        for (let i = 0; i < monthData.days.length; i++) {
            const dayObj = monthData.days[i];
            const pos = lead + i;
            const col = pos % 7;
            const row = Math.floor(pos / 7) + 1;

            const cellBox = makeBoxLayout(true, {
                x_align: Clutter.ActorAlign.CENTER,
                y_align: Clutter.ActorAlign.CENTER,
            });
            cellBox.add_child(
                new St.Label({
                    text: dayObj.day_formatted,
                    style_class: 'noble-day-num',
                    x_align: Clutter.ActorAlign.CENTER,
                })
            );
            const hasHoliday = dayObj.holidays && dayObj.holidays.length > 0;
            const hasEvent = this._showEvents && dayObj.events && dayObj.events.length > 0;
            if (hasHoliday || hasEvent) {
                cellBox.add_child(
                    new St.Label({
                        text: '•',
                        style_class: hasHoliday ? 'noble-day-dot' : 'noble-day-event-dot',
                        x_align: Clutter.ActorAlign.CENTER,
                    })
                );
            }

            let styleClass = 'noble-day-btn';
            if (isWeekendColumn(col, monthData.week_start)) {
                styleClass += ' noble-day-weekend';
            }
            if (dayObj.is_today) {
                styleClass += ' noble-day-today';
            } else if (dayObj.ethiopian === this._selectedEthiopian) {
                styleClass += ' noble-day-selected';
            }

            if (dayObj.ethiopian === this._selectedEthiopian) {
                matchedSelected = dayObj;
            }

            const btn = new St.Button({
                style_class: styleClass,
                can_focus: true,
                x_align: Clutter.ActorAlign.CENTER,
                y_align: Clutter.ActorAlign.CENTER,
                child: cellBox,
            });
            const sigId = btn.connect('clicked', () => {
                this._selectedEthiopian = dayObj.ethiopian;
                this._renderGrid();
                this._renderSelectedCard(dayObj);
            });
            this._daySignals.push([btn, sigId]);
            this._gridLayout.attach(btn, col, row, 1, 1);
        }

        if (matchedSelected) {
            this._renderSelectedCard(matchedSelected);
        } else if (this._todayData) {
            this._renderDefaultTodayCard(this._todayData);
        }
    }

    _renderSelectedCard(dayObj) {
        const isAm = this._activeLocale === 'am';
        this._dayCardTitle.text = dayObj.is_today
            ? isAm
                ? 'ዛሬ'
                : 'Today'
            : isAm
                ? 'የተመረጠ ቀን'
                : 'Selected Day';
        this._dayCardDate.text = dayObj.ethiopian_formatted;
        this._dayCardGreg.text = dayObj.gregorian_formatted || dayObj.gregorian;

        const notes = [];
        for (const h of dayObj.holidays ?? []) {
            notes.push(`• ${h.name}${h.estimated ? ' [est.]' : ''}`);
        }
        for (const f of dayObj.fasting ?? []) {
            notes.push(`• ${f.name}`);
        }
        if (this._showEvents) {
            for (const ev of dayObj.events ?? []) {
                const tm = ev.start_time ? `${ev.start_time} ` : "";
                notes.push(`• ${tm}${ev.title}`);
            }
        }
        if (notes.length > 0) {
            this._dayCardNotes.style_class = 'noble-list-item';
            this._dayCardNotes.text = notes.join('\n');
        } else {
            this._dayCardNotes.style_class = 'noble-card-muted';
            this._dayCardNotes.text = isAm ? 'ምንም በዓል የለም' : 'No Holidays';
        }
    }

    destroy() {
        this._clearDaySignals();
        for (const [actor, id] of this._signals) {
            actor.disconnect(id);
        }
        this._signals = [];
        this.actor.destroy();
    }
}
