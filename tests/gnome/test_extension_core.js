import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import System from 'system';

import {
    SUPPORTED_NOBLE_VARS,
    createNobleLauncher,
    fetchSystemdNobleEnv,
    parseNobleEnvEntries,
} from '../../integrations/gnome/env.js';
import {
    buildMonthArgs,
    executeNobleJson,
    fetchMonthCalendar,
    fetchTodayReport,
    isCancelledError,
} from '../../integrations/gnome/runner.js';
import {
    validateMonthPayload,
    validateTodayPayload,
} from '../../integrations/gnome/schema.js';
import {
    compareSemver,
    isUpdateAvailable,
} from '../../integrations/gnome/updateChecker.js';

function assert(cond, msg) {
    if (!cond) {
        throw new Error(`Assertion failed: ${msg}`);
    }
}

function assertEq(actual, expected, msg) {
    if (actual !== expected) {
        throw new Error(`Assertion failed (${msg}): expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`);
    }
}

async function assertRejects(promise, predicate, msg) {
    let threw = false;
    try {
        await promise;
    } catch (err) {
        threw = true;
        if (predicate && !predicate(err)) {
            throw new Error(`Unexpected rejection (${msg}): ${err}`);
        }
    }
    if (!threw) {
        throw new Error(`Expected promise to reject (${msg})`);
    }
}

async function runTests() {
    // 1. parseNobleEnvEntries filters strictly to supported NOBLE_* keys
    const parsed = parseNobleEnvEntries([
        'PATH=/usr/bin',
        'HOME=/home/test',
        'NOBLE_LOCALE=en',
        'NOBLE_UNRELATED=ignore',
        'NOBLE_SHOW_TIME=true',
        'INVALID_ENTRY',
    ]);
    assertEq(parsed.size, 2, 'only supported NOBLE_* vars retained');
    assertEq(parsed.get('NOBLE_LOCALE'), 'en', 'NOBLE_LOCALE extracted');
    assertEq(parsed.get('NOBLE_SHOW_TIME'), 'true', 'NOBLE_SHOW_TIME extracted');
    assert(!parsed.has('PATH'), 'PATH not copied');
    assert(!parsed.has('NOBLE_UNRELATED'), 'unsupported NOBLE_ key not copied');

    // 2. Real D-Bus org.freedesktop.systemd1.Manager.Environment query
    const dbusEnv = await fetchSystemdNobleEnv();
    assert(dbusEnv instanceof Map, 'fetchSystemdNobleEnv returns Map');
    for (const k of dbusEnv.keys()) {
        assert(SUPPORTED_NOBLE_VARS.includes(k), `unexpected key ${k}`);
    }

    // 3. Stale inherited env variables are stripped and replaced cleanly
    const staleVars = new Map([
        ['NOBLE_LOCALE', 'am'],
        ['NOBLE_NUMERALS', 'geez'],
    ]);
    const origLocale = GLib.getenv('NOBLE_LOCALE');
    const origNumerals = GLib.getenv('NOBLE_NUMERALS');
    try {
        GLib.setenv('NOBLE_LOCALE', 'en', true);
        GLib.setenv('NOBLE_NUMERALS', 'arabic', true);

        const res = await fetchTodayReport({
            fetchEnv: async () => staleVars,
        });
        assertEq(res.envSource, 'dbus', 'envSource is dbus');
        assertEq(res.data.schema_version, 1, 'schema_version is 1');
        assertEq(res.data.config.locale, 'am', 'D-Bus NOBLE_LOCALE overrides stale inherited en');
        assertEq(res.data.config.numerals, 'geez', 'D-Bus NOBLE_NUMERALS overrides stale inherited arabic');

        // Missing in systemd (empty Map) must unset stale inherited vars -> built-in defaults
        const resDefaults = await fetchTodayReport({
            fetchEnv: async () => new Map(),
        });
        assertEq(resDefaults.data.config.locale, 'am', 'missing var falls back to built-in default');
        assertEq(resDefaults.data.config.numerals, 'geez', 'missing var falls back to built-in default');
    } finally {
        if (origLocale !== null) GLib.setenv('NOBLE_LOCALE', origLocale, true);
        else GLib.unsetenv('NOBLE_LOCALE');
        if (origNumerals !== null) GLib.setenv('NOBLE_NUMERALS', origNumerals, true);
        else GLib.unsetenv('NOBLE_NUMERALS');
    }

    // 4. Invalid environment value from systemd triggers meaningful CLI failure
    await assertRejects(
        fetchTodayReport({
            fetchEnv: async () => new Map([['NOBLE_LOCALE', 'invalid_lang']]),
        }),
        err => String(err.message).includes('NOBLE_LOCALE'),
        'invalid NOBLE_LOCALE reported'
    );

    // 5. Monthly calendar JSON contract & Pagume leap/non-leap
    const pagumeLeap = await fetchMonthCalendar(2019, 13, {
        fetchEnv: async () => new Map([
            ['NOBLE_LOCALE', 'en'],
            ['NOBLE_NUMERALS', 'arabic'],
            ['NOBLE_WEEK_START', 'sunday'],
        ]),
    });
    assertEq(pagumeLeap.data.days_in_month, 6, '2019 EC Pagume has 6 days');
    assertEq(pagumeLeap.data.weekdays.length, 7, '7 weekday headings');
    assertEq(pagumeLeap.data.weekdays[0], 'Sun', 'Sunday week start');

    const pagumeStd = await fetchMonthCalendar(2018, 13, {
        fetchEnv: async () => new Map([['NOBLE_LOCALE', 'am'], ['NOBLE_NUMERALS', 'geez']]),
    });
    assertEq(pagumeStd.data.days_in_month, 5, '2018 EC Pagume has 5 days');
    assertEq(pagumeStd.data.days[0].day_formatted, '፩', 'Ge\'ez day formatting');

    // Amharic month name with Arabic numerals via CLI overrides (without mutating env)
    const amArabicMonth = await fetchMonthCalendar(2019, 3, {
        fetchEnv: async () => new Map([['NOBLE_LOCALE', 'am'], ['NOBLE_NUMERALS', 'geez']]),
        overrides: {locale: 'am', numerals: 'arabic'},
    });
    assertEq(amArabicMonth.data.month_name, 'ኅዳር', 'Amharic month name preserved');
    assertEq(amArabicMonth.data.year_formatted, '2019', 'Arabic year override applied');
    assertEq(amArabicMonth.data.days[28].day_formatted, '29', 'Arabic day override applied');

    const amArabicToday = await fetchTodayReport({
        fetchEnv: async () => new Map([['NOBLE_LOCALE', 'am'], ['NOBLE_NUMERALS', 'geez']]),
        overrides: {locale: 'am', numerals: 'arabic'},
    });
    assertEq(amArabicToday.data.config.locale, 'am', 'locale override applied');
    assertEq(amArabicToday.data.config.numerals, 'arabic', 'numerals override applied');

    // Invalid override value rejected before spawn
    let badOverride = false;
    try {
        buildMonthArgs(2019, 3, {numerals: 'roman'});
    } catch {
        badOverride = true;
    }
    assert(badOverride, 'buildMonthArgs rejects unsupported numeral override');

    // Invalid month arg check
    let threwMonthArg = false;
    try {
        buildMonthArgs(2019, 14);
    } catch {
        threwMonthArg = true;
    }
    assert(threwMonthArg, 'buildMonthArgs rejects month 14');

    // 6. Malformed JSON & incompatible schema version
    let badJson = false;
    try {
        validateTodayPayload('{not json');
    } catch {
        badJson = true;
    }
    assert(badJson, 'validateTodayPayload rejects malformed JSON');

    let badSchema = false;
    try {
        validateMonthPayload(JSON.stringify({schema_version: 99}));
    } catch (e) {
        badSchema = e.message.includes('schema_version');
    }
    assert(badSchema, 'validateMonthPayload rejects incompatible schema_version');

    // 7. Missing executable
    await assertRejects(
        executeNobleJson(['today', '--json'], {binPath: '/nonexistent/path/noble'}),
        err => err.message.includes('not found'),
        'missing executable'
    );

    // 8. Subprocess cancellation
    const cancellable = new Gio.Cancellable();
    cancellable.cancel();
    await assertRejects(
        fetchTodayReport({cancellable}),
        err => isCancelledError(err),
        'cancelled operation'
    );

    // 9. Fallback to systemd-run transient service when D-Bus fails
    const fallbackRes = await executeNobleJson(['today', '--json'], {
        allowSystemdRunFallback: true,
        fetchEnv: async () => {
            throw new Error('Simulated D-Bus failure');
        },
    });
    assertEq(fallbackRes.envSource, 'systemd-run', 'fallback used systemd-run');
    const validatedFallback = validateTodayPayload(fallbackRes.stdout);
    assertEq(validatedFallback.schema_version, 1, 'systemd-run returned valid v1 JSON');

    // 10. Graceful degradation to built-in defaults when both D-Bus and systemd-run disabled
    const defaultFallback = await executeNobleJson(['today', '--json'], {
        allowSystemdRunFallback: false,
        fetchEnv: async () => {
            throw new Error('Simulated D-Bus failure');
        },
    });
    assertEq(defaultFallback.envSource, 'defaults', 'ultimate fallback to built-in defaults');
    assertEq(createNobleLauncher(null) instanceof Gio.SubprocessLauncher, true, 'launcher created');

    // 11. Month payload with personal events preserves Day.events array
    const pagumeDays = [1, 2, 3, 4, 5].map(day => ({
        ethiopian: {year: 2019, month: 13, day},
        gregorian: {year: 2027, month: 9, day: 5 + day},
        ethiopian_day_display: String(day),
        gregorian_day_display: `Sep ${5 + day}`,
        is_today: day === 1,
        holidays: [],
        events: day === 1 ? [{
            id: 'evt-1',
            title: 'Team Sync',
            description: 'Weekly review',
            time_display: '10:00',
            duration_minutes: 30,
            is_recurring: true,
        }] : [],
    }));
    const monthWithEvents = validateMonthPayload(JSON.stringify({
        schema_version: 1,
        year: 2019,
        month: 13,
        title: 'Pagume 2019',
        weekdays: ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'],
        leading_empty_days: 1,
        days: pagumeDays,
        upcoming_holidays: [],
        active_fasting: null,
    }));
    assertEq(monthWithEvents.days[0].events.length, 1, 'month day preserves events');
    assertEq(monthWithEvents.days[0].events[0].title, 'Team Sync', 'event title preserved');

    // 12. Update checker SemVer comparison and dismissal
    assertEq(compareSemver('v0.3.0', '0.2.0'), 1, '0.3.0 > 0.2.0');
    assertEq(isUpdateAvailable('0.2.0', 'v0.3.0', ''), true, 'update available when newer');
    assertEq(isUpdateAvailable('0.2.0', 'v0.3.0', '0.3.0'), false, 'dismissed version hidden');
    assertEq(isUpdateAvailable('0.3.0', '0.3.0', ''), false, 'same version not an update');

    print('ALL_GJS_CORE_TESTS_PASSED (12/12)');
}

const loop = new GLib.MainLoop(null, false);
runTests()
    .then(() => {
        loop.quit();
    })
    .catch(err => {
        printerr(`TEST FAILURE: ${err}\n${err.stack ?? ''}`);
        loop.quit();
        System.exit(1);
    });
loop.run();
