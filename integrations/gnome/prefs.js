import Adw from 'gi://Adw';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Gtk from 'gi://Gtk';

import {ExtensionPreferences} from 'resource:///org/gnome/Shell/Extensions/js/extensions/prefs.js';

function getNobleBin() {
    return GLib.build_filenamev([GLib.get_home_dir(), '.local', 'bin', 'noble']);
}

function runNobleJson(args) {
    return new Promise((resolve, reject) => {
        const binPath = getNobleBin();
        if (!GLib.file_test(binPath, GLib.FileTest.IS_EXECUTABLE)) {
            reject(new Error(`Noble CLI not found at ${binPath}`));
            return;
        }
        const proc = Gio.Subprocess.new(
            [binPath, '--json', ...args],
            Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_PIPE
        );
        proc.communicate_utf8_async(null, null, (source, res) => {
            try {
                const [, stdout, stderr] = source.communicate_utf8_finish(res);
                if (!source.get_successful()) {
                    reject(new Error((stderr || stdout || 'noble command failed').trim()));
                    return;
                }
                resolve(JSON.parse(stdout));
            } catch (e) {
                reject(e);
            }
        });
    });
}

export default class NoblePreferences extends ExtensionPreferences {
    fillPreferencesWindow(window) {
        const settings = this.getSettings();

        const generalPage = new Adw.PreferencesPage({
            title: 'Settings',
            icon_name: 'preferences-system-symbolic',
        });

        const displayGroup = new Adw.PreferencesGroup({
            title: 'Display',
            description: 'Persist locale, numeral script, and personal event visibility.',
        });

        const localeModel = new Gtk.StringList();
        localeModel.append('System (environment.d)');
        localeModel.append('Amharic (አማርኛ)');
        localeModel.append('English');
        const localeValues = ['system', 'am', 'en'];

        const localeRow = new Adw.ComboRow({
            title: 'Language',
            model: localeModel,
            selected: Math.max(0, localeValues.indexOf(settings.get_string('locale'))),
        });
        localeRow.connect('notify::selected', () => {
            settings.set_string('locale', localeValues[localeRow.selected] ?? 'system');
        });
        displayGroup.add(localeRow);

        const numeralsModel = new Gtk.StringList();
        numeralsModel.append('System (environment.d)');
        numeralsModel.append("Ge'ez (፩, ፪, ፫)");
        numeralsModel.append('Arabic (1, 2, 3)');
        const numeralValues = ['system', 'geez', 'arabic'];

        const numeralsRow = new Adw.ComboRow({
            title: 'Numerals',
            model: numeralsModel,
            selected: Math.max(0, numeralValues.indexOf(settings.get_string('numerals'))),
        });
        numeralsRow.connect('notify::selected', () => {
            settings.set_string('numerals', numeralValues[numeralsRow.selected] ?? 'system');
        });
        displayGroup.add(numeralsRow);

        const eventsToggleRow = new Adw.SwitchRow({
            title: 'Show personal events',
            subtitle: 'Display event indicators and details in the top-bar popup',
        });
        settings.bind('show-events', eventsToggleRow, 'active', Gio.SettingsBindFlags.DEFAULT);
        displayGroup.add(eventsToggleRow);

        const reminderGroup = new Adw.PreferencesGroup({
            title: 'Reminders & Notifications',
            description: 'Desktop reminders run via the user systemd timer without a persistent daemon.',
        });

        const remindersRow = new Adw.SwitchRow({
            title: 'Enable reminders',
            subtitle: 'Send desktop notifications for scheduled events',
        });
        settings.bind('reminders-enabled', remindersRow, 'active', Gio.SettingsBindFlags.DEFAULT);
        reminderGroup.add(remindersRow);

        const defaultMinutesRow = new Adw.SpinRow({
            title: 'Default reminder offset (minutes)',
            adjustment: new Gtk.Adjustment({
                lower: 0,
                upper: 43200,
                step_increment: 5,
                page_increment: 15,
                value: settings.get_int('default-reminder-minutes'),
            }),
        });
        settings.bind(
            'default-reminder-minutes',
            defaultMinutesRow,
            'value',
            Gio.SettingsBindFlags.DEFAULT
        );
        reminderGroup.add(defaultMinutesRow);

        const updateGroup = new Adw.PreferencesGroup({
            title: 'Updates',
            description: 'Checks GitHub Releases at most once every 24 hours without running a background daemon.',
        });
        const checkUpdatesRow = new Adw.SwitchRow({
            title: 'Check for updates automatically',
            subtitle: 'Show a subtle update notice in the panel popup when a new release is available',
        });
        settings.bind('check-for-updates', checkUpdatesRow, 'active', Gio.SettingsBindFlags.DEFAULT);
        updateGroup.add(checkUpdatesRow);

        generalPage.add(displayGroup);
        generalPage.add(reminderGroup);
        generalPage.add(updateGroup);

        const eventsPage = this._buildEventsPage(settings);
        window.add(eventsPage);
        window.add(generalPage);
    }

    _buildEventsPage(settings) {
        const page = new Adw.PreferencesPage({
            title: 'Events',
            icon_name: 'x-office-calendar-symbolic',
        });

        const addGroup = new Adw.PreferencesGroup({
            title: 'Add Event',
            description: 'Create personal events and reminders stored locally in Noble.',
        });

        const titleRow = new Adw.EntryRow({title: 'Title'});
        const descRow = new Adw.EntryRow({title: 'Description (optional)'});
        const ethDateSwitch = new Adw.SwitchRow({
            title: 'Ethiopian date input',
            subtitle: 'Off: Gregorian YYYY-MM-DD, On: Ethiopian YYYY-MM-DD',
            active: false,
        });
        const todayStr = GLib.DateTime.new_now_local().format('%Y-%m-%d') ?? '2026-12-23';
        const dateRow = new Adw.EntryRow({
            title: 'Date (YYYY-MM-DD)',
            text: todayStr,
        });
        const timeRow = new Adw.EntryRow({
            title: 'Time (HH:MM, optional)',
        });

        const repeatModel = new Gtk.StringList();
        repeatModel.append('None');
        repeatModel.append('Daily');
        repeatModel.append('Weekly');
        repeatModel.append('Monthly');
        repeatModel.append('Yearly');
        const repeatValues = [null, 'daily', 'weekly', 'monthly', 'yearly'];
        const repeatRow = new Adw.ComboRow({
            title: 'Repeat',
            model: repeatModel,
            selected: 0,
        });

        const remindSpin = new Adw.SpinRow({
            title: 'Remind before (minutes)',
            adjustment: new Gtk.Adjustment({
                lower: 0,
                upper: 43200,
                step_increment: 5,
                page_increment: 15,
                value: settings.get_int('default-reminder-minutes'),
            }),
        });

        const statusRow = new Adw.ActionRow({
            title: 'Ready',
            visible: false,
        });

        const addBtn = new Gtk.Button({
            label: 'Add Event',
            valign: Gtk.Align.CENTER,
            css_classes: ['suggested-action'],
        });
        const submitRow = new Adw.ActionRow({
            title: 'Save to local calendar',
        });
        submitRow.add_suffix(addBtn);
        submitRow.activatable_widget = addBtn;

        addGroup.add(titleRow);
        addGroup.add(descRow);
        addGroup.add(ethDateSwitch);
        addGroup.add(dateRow);
        addGroup.add(timeRow);
        addGroup.add(repeatRow);
        addGroup.add(remindSpin);
        addGroup.add(submitRow);
        addGroup.add(statusRow);

        const listGroup = new Adw.PreferencesGroup({
            title: 'Scheduled Events',
            description: 'Existing personal events stored on this machine.',
        });
        let dynamicRows = [];

        const bumpRevision = () => {
            settings.set_int('events-revision', settings.get_int('events-revision') + 1);
        };

        const refreshList = async () => {
            for (const r of dynamicRows) {
                listGroup.remove(r);
            }
            dynamicRows = [];
            try {
                const data = await runNobleJson(['events', 'list']);
                const events = Array.isArray(data.events) ? data.events : [];
                if (events.length === 0) {
                    const emptyRow = new Adw.ActionRow({
                        title: 'No personal events yet',
                        subtitle: 'Use the form above to create one.',
                    });
                    listGroup.add(emptyRow);
                    dynamicRows.push(emptyRow);
                    return;
                }
                for (const ev of events) {
                    const d = ev.date;
                    const dateLabel = d ? `${d.year}-${String(d.month).padStart(2, '0')}-${String(d.day).padStart(2, '0')} E.C.` : '';
                    const timeLabel = ev.start_time ?? 'all-day';
                    const recLabel = ev.recurrence ? ` • ${ev.recurrence.frequency}` : '';
                    const row = new Adw.ActionRow({
                        title: ev.title || 'Untitled',
                        subtitle: `${dateLabel} • ${timeLabel}${recLabel}`,
                    });
                    const delBtn = new Gtk.Button({
                        icon_name: 'user-trash-symbolic',
                        valign: Gtk.Align.CENTER,
                        css_classes: ['flat'],
                        tooltip_text: 'Delete event',
                    });
                    delBtn.connect('clicked', async () => {
                        delBtn.sensitive = false;
                        try {
                            await runNobleJson(['events', 'delete', ev.id]);
                            bumpRevision();
                            await refreshList();
                        } catch (e) {
                            statusRow.title = `Delete failed: ${e.message}`;
                            statusRow.visible = true;
                            delBtn.sensitive = true;
                        }
                    });
                    row.add_suffix(delBtn);
                    listGroup.add(row);
                    dynamicRows.push(row);
                }
            } catch (e) {
                const errRow = new Adw.ActionRow({
                    title: 'Could not load events',
                    subtitle: e.message,
                });
                listGroup.add(errRow);
                dynamicRows.push(errRow);
            }
        };

        addBtn.connect('clicked', async () => {
            const title = titleRow.text.trim();
            const date = dateRow.text.trim();
            if (!title) {
                statusRow.title = 'Please enter an event title.';
                statusRow.visible = true;
                return;
            }
            if (!date) {
                statusRow.title = 'Please enter a date (YYYY-MM-DD).';
                statusRow.visible = true;
                return;
            }

            const args = ['events', 'add', '--title', title, '--date', date];
            if (descRow.text.trim()) {
                args.push('--description', descRow.text.trim());
            }
            if (ethDateSwitch.active) {
                args.push('--ethiopian');
            }
            if (timeRow.text.trim()) {
                args.push('--time', timeRow.text.trim());
            }
            const repeat = repeatValues[repeatRow.selected];
            if (repeat) {
                args.push('--repeat', repeat);
            }
            args.push('--remind', String(Math.round(remindSpin.value)));

            addBtn.sensitive = false;
            statusRow.visible = false;
            try {
                await runNobleJson(args);
                titleRow.text = '';
                descRow.text = '';
                statusRow.title = `Added "${title}".`;
                statusRow.visible = true;
                bumpRevision();
                await refreshList();
            } catch (e) {
                statusRow.title = `Error: ${e.message}`;
                statusRow.visible = true;
            } finally {
                addBtn.sensitive = true;
            }
        });

        page.add(addGroup);
        page.add(listGroup);
        refreshList();
        return page;
    }
}
