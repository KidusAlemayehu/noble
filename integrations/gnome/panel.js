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
    getNobleBinaryPath,
    getNobleUiBinaryPath,
    isCancelledError,
    isExecutableFile,
    launchNobleUi,
} from './runner.js';
import {
    RELEASES_LATEST_URL,
    UPDATE_CHECK_INTERVAL_SEC,
    fetchInstalledCliVersion,
    fetchLatestReleaseVersion,
    isUpdateAvailable,
} from './updateChecker.js';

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
            this._updateCancellable = null;
            this._todayRequestId = 0;
            this._monthRequestId = 0;
            this._viewYear = null;
            this._viewMonth = null;
            this._settings = options.settings ?? null;
            this._onOpenPreferences = options.onOpenPreferences ?? null;
            this._settingsSignalId = 0;
            this._showEvents = this._settings ? this._settings.get_boolean("show-events") : true;
            const savedLoc = this._settings ? this._settings.get_string("locale") : "system";
            const savedNum = this._settings ? this._settings.get_string("numerals") : "system";
            this._overrides = {
                locale: savedLoc && savedLoc !== "system" ? savedLoc : null,
                numerals: savedNum && savedNum !== "system" ? savedNum : null,
            };

            this._panelLabel = new St.Label({
                text: 'Noble',
                y_align: Clutter.ActorAlign.CENTER,
                style_class: 'noble-panel-label',
            });
            this.add_child(this._panelLabel);

            this._buildPopup();
            if (this._settings) {
                this._settingsSignalId = this._settings.connect("changed", (_s, key) => {
                    if (
                        key === "last-update-check" ||
                        key === "latest-known-version" ||
                        key === "dismissed-update-version"
                    ) {
                        return;
                    }
                    const loc = this._settings.get_string("locale");
                    const num = this._settings.get_string("numerals");
                    this._showEvents = this._settings.get_boolean("show-events");
                    this._overrides.locale = loc && loc !== "system" ? loc : null;
                    this._overrides.numerals = num && num !== "system" ? num : null;
                    if (key === "check-for-updates") {
                        this._syncUpdateBanner();
                        return;
                    }
                    this.refreshToday(true);
                    this.refreshMonth(this._viewYear, this._viewMonth);
                });
            }
            this._connectSignals();
            this.refreshToday();
            this._scheduleRefresh(this._dateIntervalSec);
            this._syncUpdateBanner();
        }

        _buildPopup() {
            const section = new PopupMenu.PopupMenuSection();
            this._calendarView = new CalendarPopupView({
                hasUiApp: isExecutableFile(getNobleUiBinaryPath()),
                onNavigateMonth: (year, month) => {
                    this._viewYear = year;
                    this._viewMonth = month;
                    this.refreshMonth(year, month);
                },
                onNavigateToday: () => {
                    this._viewYear = null;
                    this._viewMonth = null;
                    this.refreshToday(true);
                    this.refreshMonth(null, null);
                },
                onSelectNumerals: numerals => {
                    this._overrides.numerals = numerals;
                    if (this._settings) {
                        this._settings.set_string("numerals", numerals);
                    }
                    this.refreshToday(true);
                    this.refreshMonth(this._viewYear, this._viewMonth);
                },
                onSelectLocale: locale => {
                    this._overrides.locale = locale;
                    if (this._settings) {
                        this._settings.set_string("locale", locale);
                    }
                    this.refreshToday(true);
                    this.refreshMonth(this._viewYear, this._viewMonth);
                },
                onOpenPreferences: () => {
                    this.menu.close();
                    this._onOpenPreferences?.();
                },
                onDismissUpdate: version => {
                    if (this._settings && version) {
                        this._settings.set_string('dismissed-update-version', version);
                    }
                },
                onRefresh: () => {
                    this.refreshToday(true);
                    this.refreshMonth(this._viewYear, this._viewMonth);
                },
                onOpenUi: () => {
                    this.menu.close();
                    launchNobleUi(this._overrides);
                },
            });
            section.actor.add_child(this._calendarView.actor);
            this.menu.addMenuItem(section);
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
            if (this._updateCancellable) {
                this._updateCancellable.cancel();
                this._updateCancellable = null;
            }
            if (this._settings && this._settingsSignalId !== 0) {
                this._settings.disconnect(this._settingsSignalId);
                this._settingsSignalId = 0;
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

        async _syncUpdateBanner() {
            if (this._destroyed || !this._settings) {
                return;
            }
            if (!this._settings.get_boolean('check-for-updates')) {
                this._calendarView?.setAvailableUpdate(null);
                return;
            }

            if (this._updateCancellable) {
                this._updateCancellable.cancel();
            }
            const cancellable = new Gio.Cancellable();
            this._updateCancellable = cancellable;

            try {
                const current = await fetchInstalledCliVersion(getNobleBinaryPath(), cancellable);
                if (this._destroyed || !current) {
                    return;
                }

                let latest = this._settings.get_string('latest-known-version');
                const lastCheck = this._settings.get_int64('last-update-check');
                const nowSec = Math.floor(Date.now() / 1000);

                if (nowSec - lastCheck >= UPDATE_CHECK_INTERVAL_SEC) {
                    try {
                        const remote = await fetchLatestReleaseVersion(cancellable);
                        if (this._destroyed) {
                            return;
                        }
                        this._settings.set_int64('last-update-check', nowSec);
                        if (remote?.version) {
                            latest = remote.version;
                            this._settings.set_string('latest-known-version', latest);
                        }
                    } catch {
                        // Offline or rate-limited: ignore silently.
                    }
                }

                const dismissed = this._settings.get_string('dismissed-update-version');
                if (isUpdateAvailable(current, latest, dismissed)) {
                    this._calendarView?.setAvailableUpdate({
                        version: latest,
                        url: RELEASES_LATEST_URL,
                    });
                } else {
                    this._calendarView?.setAvailableUpdate(null);
                }
            } catch (err) {
                if (!isCancelledError(err)) {
                    this._calendarView?.setAvailableUpdate(null);
                }
            } finally {
                if (this._updateCancellable === cancellable) {
                    this._updateCancellable = null;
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
            if (this._updateCancellable) {
                this._updateCancellable.cancel();
                this._updateCancellable = null;
            }
            if (this._settings && this._settingsSignalId !== 0) {
                this._settings.disconnect(this._settingsSignalId);
                this._settingsSignalId = 0;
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
