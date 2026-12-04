import Gio from 'gi://Gio';
import GLib from 'gi://GLib';

export const SUPPORTED_NOBLE_VARS = Object.freeze([
    'NOBLE_LOCALE',
    'NOBLE_NUMERALS',
    'NOBLE_TIMEZONE',
    'NOBLE_SHOW_TIME',
    'NOBLE_SHOW_HOLIDAYS',
    'NOBLE_DATE_FORMAT',
    'NOBLE_WEEK_START',
    'NOBLE_HOLIDAY_LIMIT',
    'NOBLE_LOG_LEVEL',
]);

const SUPPORTED_SET = new Set(SUPPORTED_NOBLE_VARS);

/**
 * Extracts only supported `NOBLE_*` entries from systemd `KEY=VALUE` strings.
 */
export function parseNobleEnvEntries(entries) {
    const vars = new Map();
    if (!Array.isArray(entries)) {
        return vars;
    }
    for (const entry of entries) {
        if (typeof entry !== 'string') {
            continue;
        }
        const eq = entry.indexOf('=');
        if (eq <= 0) {
            continue;
        }
        const key = entry.slice(0, eq);
        if (SUPPORTED_SET.has(key)) {
            vars.set(key, entry.slice(eq + 1));
        }
    }
    return vars;
}

/**
 * Queries `org.freedesktop.systemd1.Manager.Environment` asynchronously over session D-Bus.
 * Never subscribes to `PropertiesChanged` because systemd marks `Environment` as
 * `EmitsChangedSignal=false`.
 */
export function fetchSystemdNobleEnv(cancellable = null, bus = Gio.DBus.session) {
    return new Promise((resolve, reject) => {
        if (cancellable?.is_cancelled()) {
            reject(new Gio.IOErrorEnum({code: Gio.IOErrorEnum.CANCELLED, message: 'Cancelled'}));
            return;
        }

        bus.call(
            'org.freedesktop.systemd1',
            '/org/freedesktop/systemd1',
            'org.freedesktop.DBus.Properties',
            'Get',
            new GLib.Variant('(ss)', ['org.freedesktop.systemd1.Manager', 'Environment']),
            new GLib.VariantType('(v)'),
            Gio.DBusCallFlags.NONE,
            2000,
            cancellable,
            (conn, res) => {
                try {
                    const reply = conn.call_finish(res);
                    const innerVariant = reply.get_child_value(0).get_variant();
                    const entries = innerVariant.get_strv();
                    resolve(parseNobleEnvEntries(entries));
                } catch (err) {
                    reject(err);
                }
            }
        );
    });
}

/**
 * Applies `systemdVars` onto `launcher` after stripping any inherited `NOBLE_*` variables.
 */
export function applyNobleEnvToLauncher(launcher, systemdVars) {
    for (const key of SUPPORTED_NOBLE_VARS) {
        launcher.unsetenv(key);
    }
    if (systemdVars) {
        for (const [key, value] of systemdVars.entries()) {
            if (SUPPORTED_SET.has(key)) {
                launcher.setenv(key, value, true);
            }
        }
    }
    return launcher;
}

/**
 * Creates a `Gio.SubprocessLauncher` configured for Noble CLI execution.
 */
export function createNobleLauncher(systemdVars) {
    const launcher = new Gio.SubprocessLauncher({
        flags: Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_PIPE,
    });
    return applyNobleEnvToLauncher(launcher, systemdVars);
}
