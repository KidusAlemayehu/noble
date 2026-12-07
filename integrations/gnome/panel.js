import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import GObject from 'gi://GObject';
import St from 'gi://St';

import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';
import * as PopupMenu from 'resource:///org/gnome/shell/ui/popupMenu.js';

import {CalendarPopupView} from './calendarView.js';
import {
    fetchMonthCalendar,
    fetchTodayReport,
    getNobleUiBinaryPath,
    isCancelledError,
    isExecutableFile,
    launchNobleUi,
} from './runner.js';

export const NoblePanelIndicator = GObject.registerClass(
    {
        GTypeName: 'NoblePanelIndicator',
    },
    class NoblePanelIndicator extends PanelMenu.Button {
        _init(options = {}) {
            super._init(0.5, 'Noble');

            this._clockIntervalSec = options.clockIntervalSec ?? 30;
            this._dateIntervalSec = options.dateIntervalSec ?? 60;
            this._activeIntervalSec = this._dateIntervalSec;

            this._destroyed = false;
            this._timerId = 0;
            this._signals = [];
            this._todayCancellable = null;
            this._monthCancellable = null;
            this._todayRequestId = 0;
            this._monthRequestId = 0;
            this._viewYear = null;
            this._viewMonth = null;
            this._overrides = {
                locale: null,
                numerals: null,
            };

            this._panelLabel = new St.Label({
                text: 'Noble',
                y_align: Clutter.ActorAlign.CENTER,
                style_class: 'noble-panel-label',
            });
            this.add_child(this._panelLabel);

            this._buildPopup();
            this._connectSignals();
            this.refreshToday();
            this._scheduleRefresh(this._dateIntervalSec);
        }

        _buildPopup() {
            const gridSection = new PopupMenu.PopupMenuSection();
            this._calendarView = new CalendarPopupView({
                onNavigateMonth: (year, month) => {
                    this._viewYear = year;
                    this._viewMonth = month;
                    this.refreshMonth(year, month);
                },
                onNavigateToday: () => {
                    this._viewYear = null;
                    this._viewMonth = null;
                    this.refreshToday();
                    this.refreshMonth(null, null);
                },
                onSelectNumerals: numerals => {
                    this._overrides.numerals = numerals;
                    this.refreshToday(true);
                    this.refreshMonth(this._viewYear, this._viewMonth);
                },
                onSelectLocale: locale => {
                    this._overrides.locale = locale;
                    this.refreshToday(true);
                    this.refreshMonth(this._viewYear, this._viewMonth);
                },
            });
            gridSection.actor.add_child(this._calendarView.actor);
            this.menu.addMenuItem(gridSection);

            this.menu.addMenuItem(new PopupMenu.PopupSeparatorMenuItem());

            this._refreshItem = new PopupMenu.PopupMenuItem('Refresh');
            this._connect(this._refreshItem, 'activate', () => {
                this.refreshToday();
                this.refreshMonth(this._viewYear, this._viewMonth);
            });
            this.menu.addMenuItem(this._refreshItem);

            if (isExecutableFile(getNobleUiBinaryPath())) {
                this._openUiItem = new PopupMenu.PopupMenuItem('Open Noble Calendar');
                this._connect(this._openUiItem, 'activate', () => {
                    launchNobleUi(this._overrides);
                });
                this.menu.addMenuItem(this._openUiItem);
            }
        }

        _connect(obj, signal, handler) {
            const id = obj.connect(signal, handler);
            this._signals.push([obj, id]);
        }

        _connectSignals() {
            this._connect(this.menu, 'open-state-changed', (_menu, isOpen) => {
                if (isOpen && !this._destroyed) {
                    this.refreshToday();
                    this.refreshMonth(this._viewYear, this._viewMonth);
                }
            });
        }

        _scheduleRefresh(seconds) {
            if (this._destroyed) {
                return;
            }
            if (this._timerId !== 0) {
                GLib.Source.remove(this._timerId);
                this._timerId = 0;
            }
            this._activeIntervalSec = Math.max(5, seconds);
            this._timerId = GLib.timeout_add_seconds(
                GLib.PRIORITY_DEFAULT,
                this._activeIntervalSec,
                () => {
                    if (this._destroyed) {
                        this._timerId = 0;
                        return GLib.SOURCE_REMOVE;
                    }
                    this.refreshToday();
                    return GLib.SOURCE_CONTINUE;
                }
            );
        }

        async refreshToday(force = false) {
            if (this._destroyed) {
                return;
            }
            if (this._todayCancellable !== null) {
                if (!force) {
                    return;
                }
                this._todayCancellable.cancel();
                this._todayCancellable = null;
            }

            const requestId = ++this._todayRequestId;
            const cancellable = new Gio.Cancellable();
            this._todayCancellable = cancellable;

            try {
                const {data} = await fetchTodayReport({
                    cancellable,
                    allowSystemdRunFallback: true,
                    overrides: this._overrides,
                });
                if (this._destroyed || requestId !== this._todayRequestId) {
                    return;
                }

                this._panelLabel.text = data.panel_label;
                this._calendarView.updateTodaySummary(data);

                const isAm = data.config?.locale === 'am';
                this._refreshItem.label.text = isAm ? 'አድስ' : 'Refresh';
                if (this._openUiItem) {
                    this._openUiItem.label.text = isAm
                        ? 'የኖብል ቀን መቁጠሪያ ክፈት'
                        : 'Open Noble Calendar';
                }

                const desiredInterval = data.config?.show_time
                    ? this._clockIntervalSec
                    : this._dateIntervalSec;
                if (desiredInterval !== this._activeIntervalSec) {
                    this._scheduleRefresh(desiredInterval);
                }
            } catch (err) {
                if (this._destroyed || isCancelledError(err)) {
                    return;
                }
                this._panelLabel.text = 'Noble (!)';
                this._calendarView.setError(err.message);
            } finally {
                if (this._todayCancellable === cancellable) {
                    this._todayCancellable = null;
                }
            }
        }

        async refreshMonth(year = null, month = null) {
            if (this._destroyed) {
                return;
            }
            if (this._monthCancellable) {
                this._monthCancellable.cancel();
                this._monthCancellable = null;
            }

            const requestId = ++this._monthRequestId;
            const cancellable = new Gio.Cancellable();
            this._monthCancellable = cancellable;

            try {
                const {data} = await fetchMonthCalendar(year, month, {
                    cancellable,
                    allowSystemdRunFallback: true,
                    overrides: this._overrides,
                });
                if (this._destroyed || requestId !== this._monthRequestId) {
                    return;
                }
                this._viewYear = data.year;
                this._viewMonth = data.month;
                this._calendarView.updateMonthGrid(data);
            } catch (err) {
                if (this._destroyed || isCancelledError(err)) {
                    return;
                }
                this._calendarView.setError(err.message);
            } finally {
                if (this._monthCancellable === cancellable) {
                    this._monthCancellable = null;
                }
            }
        }

        destroy() {
            this._destroyed = true;

            if (this._timerId !== 0) {
                GLib.Source.remove(this._timerId);
                this._timerId = 0;
            }
            if (this._todayCancellable) {
                this._todayCancellable.cancel();
                this._todayCancellable = null;
            }
            if (this._monthCancellable) {
                this._monthCancellable.cancel();
                this._monthCancellable = null;
            }
            for (const [obj, id] of this._signals) {
                obj.disconnect(id);
            }
            this._signals = [];

            if (this._calendarView) {
                this._calendarView.destroy();
                this._calendarView = null;
            }

            super.destroy();
        }
    }
);
