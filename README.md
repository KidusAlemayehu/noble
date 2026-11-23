# Noble — Ethiopian Calendar for Linux

Lightweight, memory-safe Ethiopian calendar engine, CLI, systemd environment integration, and GNOME desktop tooling written in Rust (`#![forbid(unsafe_code)]`).

## Architecture

- [`crates/noble-core`](crates/noble-core): Zero-runtime-dependency Ethiopian calendar engine (Julian Day Number conversions, date validation, Ge'ez numerals, Amharic/English localization, 6-hour Ethiopian clock, fixed holidays, Bahire Hasab computus, fasting periods, and observation-flagged Islamic holiday estimates). Validated against static fixtures and `icu_calendar` (`2.4.0`) in dev-tests. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).
- [`apps/noble-cli`](apps/noble-cli): Lightweight CLI (`noble`) reading OS-provided `NOBLE_*` configuration once per process via `typedenv` (`0.2.1`, `default-features = false`).
- [`apps/noble-ui`](apps/noble-ui): Native GTK4/Libadwaita monthly calendar application consuming `noble-core`, kept outside the CLI dependency graph.
- [`integrations/`](integrations): Thin GNOME top-panel launcher for [Argos](integrations/argos/noble.1m.sh) and [Executor](integrations/executor/README.md) documentation.
- [`packaging/`](packaging): Default `systemd` `environment.d` file ([`60-noble.conf`](packaging/environment.d/60-noble.conf)), user-level [`install.sh`](packaging/install.sh), and safe [`uninstall.sh`](packaging/uninstall.sh).

## Quick Start

```bash
make release
make install          # installs ~/.local/bin/noble and ~/.config/environment.d/60-noble.conf
make install-argos    # also installs ~/.config/argos/noble.1m.sh
```

No root privileges, `.env` files, or background daemon are required. Existing user modifications in `60-noble.conf` are preserved on upgrade.

## Make Targets

- `make build`: Compile workspace crates in debug mode.
- `make release`: Build LTO-optimized, stripped release binaries (`opt-level = "z"`, `panic = "abort"`).
- `make test`: Run all workspace unit, calendar/ICU4X, Bahire Hasab, CLI/env, and packaging tests.
- `make install`: Build release binary and install `noble` to `~/.local/bin/` plus default `60-noble.conf` if absent.
- `make install-argos`: Same as `make install`, plus executable `noble.1m.sh` in `$XDG_CONFIG_HOME/argos` (or `~/.config/argos`).
- `make uninstall`: Remove installed `noble` binary and Argos script while preserving `60-noble.conf` (pass `./packaging/uninstall.sh --purge-config` to delete verified Noble config).
- `make benchmark`: Measure release binary size, cold/warm execution latency, peak RSS, and conversion throughput.
- `make build-ui`: Compile the separate `noble-ui` GTK4/Libadwaita binary.

## CLI Usage

```bash
noble today
noble date 2026-12-08
noble date --ethiopian 2019-03-29
noble holidays 2019
noble convert 2026-12-08 --to eth
noble convert --from eth 2019-13-06
noble --argos
noble --json today
noble --version
```

Explicit CLI flags (`--locale`, `--numerals`, `--timezone`, `--format`, `--time`/`--no-time`, `--holidays`/`--no-holidays`, `--limit`) override `NOBLE_*` environment variables without mutating the process environment.

## Configuration (`systemd environment.d`)

Default configuration installed to `$XDG_CONFIG_HOME/environment.d/60-noble.conf` (or `~/.config/environment.d/60-noble.conf`):

| Variable | Default | Description |
|---|---|---|
| `NOBLE_LOCALE` | `am` | `am` or `en` |
| `NOBLE_NUMERALS` | `geez` | `geez` or `arabic` |
| `NOBLE_TIMEZONE` | `system` | `system` or IANA name (e.g. `Africa/Addis_Ababa`) |
| `NOBLE_SHOW_TIME` | `false` | Show Ethiopian 12-hour clock |
| `NOBLE_SHOW_HOLIDAYS` | `true` | Show today's and upcoming holidays |
| `NOBLE_DATE_FORMAT` | `long` | `short`, `medium`, or `long` |
| `NOBLE_WEEK_START` | `sunday` | `sunday` or `monday` |
| `NOBLE_HOLIDAY_LIMIT` | `5` | Upcoming holidays count (`1..=100`) |
| `NOBLE_LOG_LEVEL` | `warn` | `error`, `warn`, `info`, `debug`, or `trace` |

Explicitly configured invalid values fail fast with a clear error naming the variable; they never silently fall back to defaults.

### Refreshing and Verifying Environment Inheritance

1. Reload the systemd user environment generator:

   ```bash
   systemctl --user daemon-reload
   ```

2. Verify systemd user manager environment:

   ```bash
   systemctl --user show-environment | grep '^NOBLE_'
   ```

3. Verify execution under a fresh systemd user-session child:

   ```bash
   systemd-run --user --pipe --wait ~/.config/argos/noble.1m.sh
   ```

4. Check the running GNOME Shell process environment:

   ```bash
   tr '\0' '\n' < /proc/$(pgrep -u "$USER" -x gnome-shell)/environ | grep '^NOBLE_'
   ```

   Note: `systemctl --user daemon-reload` updates the systemd user manager for newly started systemd units, **not** an already-running `gnome-shell` process. Log out and log back in after modifying `60-noble.conf` so GNOME Shell (and Argos/Executor scripts spawned by GNOME Shell) inherit the updated environment.

## Building `noble-ui` (GTK4 / Libadwaita)

`noble-ui` requires system GTK4 and Libadwaita development headers (e.g. on Debian/Ubuntu):

```bash
sudo apt install libgtk-4-dev libadwaita-1-dev pkg-config
make build-ui
```

## Troubleshooting

- **Configuration error on startup**: Inspect `~/.config/environment.d/60-noble.conf` or `env | grep '^NOBLE_'`. Noble intentionally rejects invalid values instead of masking typos.
- **Panel shows defaults after editing `60-noble.conf`**: Run `systemctl --user daemon-reload` and start a new GNOME session (log out/in) so `gnome-shell` re-inherits the user manager environment.
- **Argos shows `noble binary not found`**: Ensure `~/.local/bin` is populated via `make install` and executable (`chmod +x ~/.local/bin/noble`).
