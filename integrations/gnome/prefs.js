import Adw from 'gi://Adw';
import Gio from 'gi://Gio';
import Gtk from 'gi://Gtk';

import {ExtensionPreferences} from 'resource:///org/gnome/Shell/Extensions/js/extensions/prefs.js';

export default class NoblePreferences extends ExtensionPreferences {
    fillPreferencesWindow(window) {
        const settings = this.getSettings();

        const page = new Adw.PreferencesPage({
            title: 'Noble',
            icon_name: 'x-office-calendar-symbolic',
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

        const eventsRow = new Adw.SwitchRow({
            title: 'Show personal events',
            subtitle: 'Display event indicators and details in the top-bar popup',
        });
        settings.bind('show-events', eventsRow, 'active', Gio.SettingsBindFlags.DEFAULT);
        displayGroup.add(eventsRow);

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

        page.add(displayGroup);
        page.add(reminderGroup);
        window.add(page);
    }
}
