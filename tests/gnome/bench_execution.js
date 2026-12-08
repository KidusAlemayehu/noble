import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import System from 'system';

import {createNobleLauncher, fetchSystemdNobleEnv} from '../../integrations/gnome/env.js';
import {getNobleBinaryPath, runSubprocessAsync} from '../../integrations/gnome/runner.js';

function stats(samplesMs) {
    const sorted = [...samplesMs].sort((a, b) => a - b);
    const n = sorted.length;
    const median = sorted[Math.floor(n / 2)];
    const p95 = sorted[Math.min(n - 1, Math.ceil(n * 0.95) - 1)];
    const max = sorted[n - 1];
    return {
        median: median.toFixed(2),
        p95: p95.toFixed(2),
        max: max.toFixed(2),
    };
}

async function bench(iterations = 25) {
    const binPath = getNobleBinaryPath();
    const systemdRunPath = GLib.find_program_in_path('systemd-run');

    // Warmup
    await runSubprocessAsync([binPath, 'today', '--json'], createNobleLauncher(null));

    const directTimes = [];
    for (let i = 0; i < iterations; i++) {
        const t0 = GLib.get_monotonic_time();
        await runSubprocessAsync([binPath, 'today', '--json'], createNobleLauncher(null));
        directTimes.push((GLib.get_monotonic_time() - t0) / 1000.0);
    }

    const dbusQueryTimes = [];
    const dbusExecTimes = [];
    const dbusTotalTimes = [];
    for (let i = 0; i < iterations; i++) {
        const t0 = GLib.get_monotonic_time();
        const envVars = await fetchSystemdNobleEnv();
        const t1 = GLib.get_monotonic_time();
        await runSubprocessAsync([binPath, 'today', '--json'], createNobleLauncher(envVars));
        const t2 = GLib.get_monotonic_time();
        dbusQueryTimes.push((t1 - t0) / 1000.0);
        dbusExecTimes.push((t2 - t1) / 1000.0);
        dbusTotalTimes.push((t2 - t0) / 1000.0);
    }

    const sdRunTimes = [];
    if (systemdRunPath) {
        for (let i = 0; i < iterations; i++) {
            const launcher = new Gio.SubprocessLauncher({
                flags: Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_PIPE,
            });
            const t0 = GLib.get_monotonic_time();
            await runSubprocessAsync(
                [
                    systemdRunPath,
                    '--user',
                    '--pipe',
                    '--wait',
                    '--collect',
                    '--property=Type=exec',
                    '--',
                    binPath,
                    'today',
                    '--json',
                ],
                launcher
            );
            sdRunTimes.push((GLib.get_monotonic_time() - t0) / 1000.0);
        }
    }

    const d = stats(directTimes);
    const dq = stats(dbusQueryTimes);
    const de = stats(dbusExecTimes);
    const dt = stats(dbusTotalTimes);
    print(`=== GNOME GJS Execution Benchmarks (${iterations} runs, monotonic) ===`);
    print(`1. Direct Gio.Subprocess:         median=${d.median}ms  p95=${d.p95}ms  max=${d.max}ms`);
    print(`2a. D-Bus Environment.Get only:   median=${dq.median}ms  p95=${dq.p95}ms  max=${dq.max}ms`);
    print(`2b. Gio.Subprocess after D-Bus:   median=${de.median}ms  p95=${de.p95}ms  max=${de.max}ms`);
    print(`2c. D-Bus + Gio.Subprocess total: median=${dt.median}ms  p95=${dt.p95}ms  max=${dt.max}ms`);
    if (sdRunTimes.length > 0) {
        const s = stats(sdRunTimes);
        print(`3. Transient systemd-run service: median=${s.median}ms  p95=${s.p95}ms  max=${s.max}ms`);
    }
}

const loop = new GLib.MainLoop(null, false);
bench()
    .then(() => loop.quit())
    .catch(err => {
        printerr(`Benchmark error: ${err}`);
        loop.quit();
        System.exit(1);
    });
loop.run();
