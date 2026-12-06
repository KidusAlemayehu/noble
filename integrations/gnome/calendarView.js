import Clutter from 'gi://Clutter';
import St from 'gi://St';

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

/**
 * Pure interactive monthly calendar view driven entirely by Rust CLI JSON payloads.
 */
export class CalendarPopupView {
    constructor(callbacks) {
        this._callbacks = callbacks;
        this._signals = [];
        this._daySignals = [];
        this._monthData = null;
        this._selectedEthiopian = null;
        this._activeLocale = 'am';
        this._activeNumerals = 'geez';

        this.actor = makeBoxLayout(true, {
            style_class: 'noble-popup-root',
            x_expand: true,
        });

        // Summary header
        this._summaryDateLabel = new St.Label({
            text: 'Loading…',
            style_class: 'noble-summary-title',
        });
        this._summaryGregLabel = new St.Label({
            text: '',
            style_class: 'noble-muted',
        });
        this._summaryTimeLabel = new St.Label({
            text: '',
            style_class: 'noble-muted',
            visible: false,
        });
        this._summaryFastingLabel = new St.Label({
            text: '',
            style_class: 'noble-list-item',
            visible: false,
        });
        this._errorLabel = new St.Label({
            text: '',
            style_class: 'noble-error',
            visible: false,
        });
        this._errorLabel.clutter_text.line_wrap = true;

        this.actor.add_child(this._summaryDateLabel);
        this.actor.add_child(this._summaryGregLabel);
        this.actor.add_child(this._summaryTimeLabel);
        this.actor.add_child(this._summaryFastingLabel);
        this.actor.add_child(this._errorLabel);

        // Quick display options (Ge'ez vs Arabic numerals + Amharic vs English)
        const toggleBar = makeBoxLayout(false, {
            style_class: 'noble-toggle-bar',
            x_expand: true,
        });

        const numeralsGroup = makeBoxLayout(false, {style_class: 'noble-toggle-group'});
        this._geezBtn = new St.Button({
            label: 'ግዕዝ',
            style_class: 'button noble-toggle-btn noble-toggle-active',
            can_focus: true,
        });
        this._arabicBtn = new St.Button({
            label: '123',
            style_class: 'button noble-toggle-btn',
            can_focus: true,
        });
        numeralsGroup.add_child(this._geezBtn);
        numeralsGroup.add_child(this._arabicBtn);

        const localeGroup = makeBoxLayout(false, {
            style_class: 'noble-toggle-group',
            x_expand: true,
            x_align: Clutter.ActorAlign.END,
        });
        this._amBtn = new St.Button({
            label: 'አማ',
            style_class: 'button noble-toggle-btn noble-toggle-active',
            can_focus: true,
        });
        this._enBtn = new St.Button({
            label: 'EN',
            style_class: 'button noble-toggle-btn',
            can_focus: true,
        });
        localeGroup.add_child(this._amBtn);
        localeGroup.add_child(this._enBtn);

        toggleBar.add_child(numeralsGroup);
        toggleBar.add_child(localeGroup);
        this.actor.add_child(toggleBar);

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

        // Month navigation bar
        const navBar = makeBoxLayout(false, {
            style_class: 'noble-nav-bar',
            x_expand: true,
        });

        this._prevBtn = new St.Button({
            style_class: 'button noble-nav-btn',
            can_focus: true,
            child: new St.Icon({
                icon_name: 'go-previous-symbolic',
                icon_size: 14,
            }),
        });
        this._todayBtn = new St.Button({
            label: 'Today',
            style_class: 'button noble-nav-btn',
            can_focus: true,
        });
        this._nextBtn = new St.Button({
            style_class: 'button noble-nav-btn',
            can_focus: true,
            child: new St.Icon({
                icon_name: 'go-next-symbolic',
                icon_size: 14,
            }),
        });
        this._monthTitleLabel = new St.Label({
            text: '',
            style_class: 'noble-nav-title',
            x_expand: true,
            x_align: Clutter.ActorAlign.CENTER,
            y_align: Clutter.ActorAlign.CENTER,
        });

        navBar.add_child(this._prevBtn);
        navBar.add_child(this._monthTitleLabel);
        navBar.add_child(this._todayBtn);
        navBar.add_child(this._nextBtn);
        this.actor.add_child(navBar);

        this._connect(this._prevBtn, 'clicked', () => {
            if (this._monthData?.prev_year && this._monthData?.prev_month) {
                this._callbacks.onNavigateMonth(
                    this._monthData.prev_year,
                    this._monthData.prev_month
                );
            }
        });
        this._connect(this._nextBtn, 'clicked', () => {
            if (this._monthData?.next_year && this._monthData?.next_month) {
                this._callbacks.onNavigateMonth(
                    this._monthData.next_year,
                    this._monthData.next_month
                );
            }
        });
        this._connect(this._todayBtn, 'clicked', () => {
            this._selectedEthiopian = null;
            this._callbacks.onNavigateToday();
        });

        // 7-column calendar grid
        this._gridLayout = new Clutter.GridLayout({
            column_homogeneous: true,
            column_spacing: 3,
            row_spacing: 3,
        });
        this._grid = new St.Widget({
            layout_manager: this._gridLayout,
            x_expand: true,
        });
        this.actor.add_child(this._grid);

        // Selected day detail box
        this._selectedBox = makeBoxLayout(true, {
            x_expand: true,
            visible: false,
        });
        this._selectedTitle = new St.Label({style_class: 'noble-section-title'});
        this._selectedDetails = new St.Label({style_class: 'noble-list-item'});
        this._selectedDetails.clutter_text.line_wrap = true;
        this._selectedBox.add_child(this._selectedTitle);
        this._selectedBox.add_child(this._selectedDetails);
        this.actor.add_child(this._selectedBox);

        // Upcoming holidays section
        this._upcomingBox = makeBoxLayout(true, {
            x_expand: true,
            visible: false,
        });
        this._upcomingHeader = new St.Label({
            text: 'Upcoming Holidays',
            style_class: 'noble-section-title',
        });
        this._upcomingList = makeBoxLayout(true, {x_expand: true});
        this._upcomingBox.add_child(this._upcomingHeader);
        this._upcomingBox.add_child(this._upcomingList);
        this.actor.add_child(this._upcomingBox);
    }

    _connect(actor, signal, handler) {
        const id = actor.connect(signal, handler);
        this._signals.push([actor, id]);
    }

    _clearDaySignals() {
        if (!this._daySignals) {
            this._daySignals = [];
            return;
        }
        for (const [actor, id] of this._daySignals) {
            actor.disconnect(id);
        }
        this._daySignals = [];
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
        this._activeLocale = todayData.config?.locale === 'en' ? 'en' : 'am';
        this._activeNumerals = todayData.config?.numerals === 'arabic' ? 'arabic' : 'geez';
        const isAm = this._activeLocale === 'am';
        const isArabic = this._activeNumerals === 'arabic';
        this._todayBtn.label = isAm ? 'ዛሬ' : 'Today';
        this._upcomingHeader.text = isAm ? 'ቀጣይ በዓላት' : 'Upcoming Holidays';
        this._geezBtn.label = isAm ? 'ግዕዝ' : "Ge'ez";
        this._geezBtn.style_class = isArabic
            ? 'button noble-toggle-btn'
            : 'button noble-toggle-btn noble-toggle-active';
        this._arabicBtn.style_class = isArabic
            ? 'button noble-toggle-btn noble-toggle-active'
            : 'button noble-toggle-btn';
        this._amBtn.style_class = isAm
            ? 'button noble-toggle-btn noble-toggle-active'
            : 'button noble-toggle-btn';
        this._enBtn.style_class = isAm
            ? 'button noble-toggle-btn'
            : 'button noble-toggle-btn noble-toggle-active';

        this._summaryDateLabel.text = todayData.ethiopian_formatted;
        this._summaryGregLabel.text = todayData.gregorian_formatted || todayData.gregorian;

        if (todayData.time?.formatted) {
            this._summaryTimeLabel.text = `${todayData.time.formatted} (${todayData.time.timezone})`;
            this._summaryTimeLabel.visible = true;
        } else {
            this._summaryTimeLabel.visible = false;
        }

        if (todayData.fasting.length > 0) {
            const prefix = isAm ? 'ጾም' : 'Fasting';
            this._summaryFastingLabel.text = `${prefix}: ${todayData.fasting.map(f => f.name).join(', ')}`;
            this._summaryFastingLabel.visible = true;
        } else {
            this._summaryFastingLabel.visible = false;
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
            this._upcomingBox.visible = true;
        } else {
            this._upcomingBox.visible = false;
        }
    }

    updateMonthGrid(monthData) {
        this._monthData = monthData;
        this._monthTitleLabel.text = monthData.title;
        this._prevBtn.reactive = Boolean(monthData.prev_year && monthData.prev_month);
        this._prevBtn.opacity = this._prevBtn.reactive ? 255 : 90;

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

            const cellBox = makeBoxLayout(true, {x_expand: true});
            const ethLbl = new St.Label({
                text: dayObj.day_formatted,
                style_class: 'noble-day-eth',
                x_align: Clutter.ActorAlign.CENTER,
            });
            const gregLbl = new St.Label({
                text: dayObj.gregorian_short,
                style_class: 'noble-day-greg',
                x_align: Clutter.ActorAlign.CENTER,
            });
            cellBox.add_child(ethLbl);
            cellBox.add_child(gregLbl);

            if (dayObj.holidays && dayObj.holidays.length > 0) {
                cellBox.add_child(
                    new St.Label({
                        text: '•',
                        style_class: 'noble-day-holiday-dot',
                        x_align: Clutter.ActorAlign.CENTER,
                    })
                );
            }

            let styleClass = 'noble-day-btn';
            if (dayObj.is_today) {
                styleClass += ' noble-day-today';
            }
            if (dayObj.ethiopian === this._selectedEthiopian) {
                styleClass += ' noble-day-selected';
                matchedSelected = dayObj;
            }

            const btn = new St.Button({
                style_class: styleClass,
                can_focus: true,
                child: cellBox,
            });
            const sigId = btn.connect('clicked', () => {
                this._selectedEthiopian = dayObj.ethiopian;
                this._renderGrid();
                this._renderSelectedDay(dayObj);
            });
            this._daySignals.push([btn, sigId]);
            this._gridLayout.attach(btn, col, row, 1, 1);
        }

        if (matchedSelected) {
            this._renderSelectedDay(matchedSelected);
        } else {
            this._selectedBox.visible = false;
        }
    }

    _renderSelectedDay(dayObj) {
        this._selectedTitle.text = `${dayObj.ethiopian_formatted} (${dayObj.gregorian})`;
        const lines = [];
        for (const h of dayObj.holidays ?? []) {
            lines.push(`• ${h.name}${h.estimated ? ' [est.]' : ''}`);
        }
        for (const f of dayObj.fasting ?? []) {
            lines.push(`• ${f.name}`);
        }
        this._selectedDetails.text = lines.join('\n');
        this._selectedBox.visible = true;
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
