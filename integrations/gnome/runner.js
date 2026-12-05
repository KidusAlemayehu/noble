import Gio from 'gi://Gio';
import GLib from 'gi://GLib';

import {createNobleLauncher, fetchSystemdNobleEnv} from './env.js';
import {validateMonthPayload, validateTodayPayload} from './schema.js';

export function getNobleBinaryPath() {
    return GLib.build_filenamev([GLib.get_home_dir(), '.local', 'bin', 'noble']);
}

export function getNobleUiBinaryPath() {
    return GLib.build_filenamev([GLib.get_home_dir(), '.local', 'bin', 'noble-ui']);
}

export function isExecutableFile(path) {
    return (
        GLib.file_test(path, GLib.FileTest.EXISTS) &&
        GLib.file_test(path, GLib.FileTest.IS_EXECUTABLE) &&
        !GLib.file_test(path, GLib.FileTest.IS_DIR)
    );
}

const ALLOWED_NUMERALS = new Set(['geez', 'arabic']);
const ALLOWED_LOCALES = new Set(['am', 'en']);

function appendOverrideArgs(argv, overrides = {}) {
    if (overrides.locale !== undefined && overrides.locale !== null) {
        if (!ALLOWED_LOCALES.has(overrides.locale)) {
            throw new Error(`Invalid locale override: ${overrides.locale}`);
        }
        argv.push('--locale', overrides.locale);
    }
    if (overrides.numerals !== undefined && overrides.numerals !== null) {
        if (!ALLOWED_NUMERALS.has(overrides.numerals)) {
            throw new Error(`Invalid numerals override: ${overrides.numerals}`);
        }
        argv.push('--numerals', overrides.numerals);
    }
    return argv;
}

export function buildTodayArgs(overrides = {}) {
    return appendOverrideArgs(['today', '--json'], overrides);
}

export function buildMonthArgs(year = null, month = null, overrides = {}) {
    let argv;
    if (year === null && month === null) {
        argv = ['month', '--json'];
    } else if (
        !Number.isInteger(year) ||
        year < 1 ||
        !Number.isInteger(month) ||
        month < 1 ||
        month > 13
    ) {
        throw new Error(`Invalid Ethiopian year/month arguments: (${year}, ${month})`);
    } else {
        argv = ['month', String(year), String(month), '--json'];
    }
    return appendOverrideArgs(argv, overrides);
}

export function runSubprocessAsync(argv, launcher, cancellable = null) {
    return new Promise((resolve, reject) => {
        if (cancellable?.is_cancelled()) {
            reject(
                new Gio.IOErrorEnum({
                    code: Gio.IOErrorEnum.CANCELLED,
                    message: 'Cancelled',
                })
            );
            return;
        }

        let proc;
        try {
            proc = launcher.spawnv(argv);
        } catch (err) {
            reject(err);
            return;
        }

        proc.communicate_utf8_async(null, cancellable, (p, res) => {
            try {
                const [, stdout, stderr] = p.communicate_utf8_finish(res);
                if (!p.get_successful()) {
                    const status = p.get_if_exited()
                        ? `exit code ${p.get_exit_status()}`
                        : 'terminated abnormally';
                    const detail = (stderr ?? '').trim();
                    reject(
                        new Error(
                            detail ? `noble failed (${status}): ${detail}` : `noble failed (${status})`
                        )
                    );
                    return;
                }
                resolve({stdout: stdout ?? '', stderr: stderr ?? ''});
            } catch (err) {
                reject(err);
            }
        });
    });
}

function createSystemdRunLauncher() {
    return new Gio.SubprocessLauncher({
        flags: Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_PIPE,
    });
}

function findSystemdRun() {
    return GLib.find_program_in_path('systemd-run');
}

/**
 * Executes `noble` asynchronously with environment synchronization:
 * 1. Fetch fresh `NOBLE_*` vars via systemd D-Bus + spawn `noble` via `Gio.SubprocessLauncher`.
 * 2. On D-Bus failure, optionally fall back to a transient `systemd-run --user` service.
 * 3. As final fallback, run `noble` with inherited `NOBLE_*` vars cleared (built-in defaults).
 */
export async function executeNobleJson(args, options = {}) {
    const binPath = options.binPath ?? getNobleBinaryPath();
    if (!isExecutableFile(binPath)) {
        throw new Error(`Noble CLI binary not found or not executable at ${binPath}`);
    }

    const cancellable = options.cancellable ?? null;
    const allowSystemdRunFallback = options.allowSystemdRunFallback ?? false;
    const fetchEnv = options.fetchEnv ?? fetchSystemdNobleEnv;

    let systemdVars = null;
    let envSource = 'dbus';
    let dbusError = null;

    try {
        systemdVars = await fetchEnv(cancellable);
    } catch (err) {
        if (isCancelledError(err)) {
            throw err;
        }
        dbusError = err;
        systemdVars = null;
    }

    if (systemdVars !== null) {
        const launcher = createNobleLauncher(systemdVars);
        const {stdout} = await runSubprocessAsync([binPath, ...args], launcher, cancellable);
        return {stdout, envSource, dbusError: null};
    }

    if (allowSystemdRunFallback) {
        const systemdRunPath = findSystemdRun();
        if (systemdRunPath) {
            try {
                const sdArgv = [
                    systemdRunPath,
                    '--user',
                    '--pipe',
                    '--wait',
                    '--collect',
                    '--property=Type=exec',
                    '--',
                    binPath,
                    ...args,
                ];
                const {stdout} = await runSubprocessAsync(
                    sdArgv,
                    createSystemdRunLauncher(),
                    cancellable
                );
                return {stdout, envSource: 'systemd-run', dbusError};
            } catch (sdErr) {
                if (isCancelledError(sdErr)) {
                    throw sdErr;
                }
            }
        }
    }

    // Ultimate fallback: clear stale inherited NOBLE_* vars so built-in Noble defaults apply.
    const cleanLauncher = createNobleLauncher(null);
    const {stdout} = await runSubprocessAsync([binPath, ...args], cleanLauncher, cancellable);
    return {stdout, envSource: 'defaults', dbusError};
}

export async function fetchTodayReport(options = {}) {
    const {stdout, envSource} = await executeNobleJson(
        buildTodayArgs(options.overrides),
        options
    );
    return {data: validateTodayPayload(stdout), envSource};
}

export async function fetchMonthCalendar(year = null, month = null, options = {}) {
    const {stdout, envSource} = await executeNobleJson(
        buildMonthArgs(year, month, options.overrides),
        options
    );
    return {data: validateMonthPayload(stdout), envSource};
}

export function launchNobleUi(overrides = {}, uiPath = getNobleUiBinaryPath()) {
    if (!isExecutableFile(uiPath)) {
        return false;
    }
    const launcher = new Gio.SubprocessLauncher({
        flags: Gio.SubprocessFlags.NONE,
    });
    if (overrides.locale && ALLOWED_LOCALES.has(overrides.locale)) {
        launcher.setenv('NOBLE_LOCALE', overrides.locale, true);
    }
    if (overrides.numerals && ALLOWED_NUMERALS.has(overrides.numerals)) {
        launcher.setenv('NOBLE_NUMERALS', overrides.numerals, true);
    }
    launcher.spawnv([uiPath]);
    return true;
}

export function isCancelledError(err) {
    return (
        err instanceof GLib.Error &&
        err.matches(Gio.io_error_quark(), Gio.IOErrorEnum.CANCELLED)
    );
}
