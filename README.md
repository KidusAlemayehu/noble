<p align="center">
  <img src="assets/noble-icon.svg" alt="Noble Ethiopian Calendar" width="96" />
</p>

# Noble — Ethiopian Calendar for Linux & macOS

Lightweight, memory-safe Ethiopian calendar engine, CLI, GNOME desktop integration, and native macOS SwiftUI menu-bar utility written in Rust (`#![forbid(unsafe_code)]` in core and CLI).

## Architecture

- [`crates/noble-core`](crates/noble-core): Zero-runtime-dependency Ethiopian calendar engine (Julian Day Number conversions, date validation, Ge'ez numerals, Amharic/English localization, 6-hour Ethiopian clock, fixed holidays, Bahire Hasab computus, fasting periods, and observation-flagged Islamic holiday estimates). Validated against static fixtures and `icu_calendar` (`2.4.0`) in dev-tests. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).
- [`crates/noble-ffi`](crates/noble-ffi): C-compatible static library exposing versioned JSON calendar operations over `noble-core` for native desktop bindings such as Swift/macOS.
- [`apps/noble-cli`](apps/noble-cli): Lightweight CLI (`noble`) reading OS-provided `NOBLE_*` configuration once per process via `typedenv` (`0.2.1`, `default-features = false`).
- [`apps/noble-ui`](apps/noble-ui): Native GTK4/Libadwaita monthly calendar application consuming `noble-core`, kept outside the CLI dependency graph.
- [`apps/noble-macos`](apps/noble-macos): Native macOS 13+ SwiftUI menu-bar utility (`MenuBarExtra`) and full calendar window backed by `noble-ffi` *(compiled and `swift test` verified on Apple Silicon CI; `Noble-v0.2.0-macos-arm64-adhoc.zip` available in [v0.2.0](https://github.com/KidusAlemayehu/noble/releases/tag/v0.2.0))*. See [apps/noble-macos/README.md](apps/noble-macos/README.md).
- [`integrations/`](integrations): First-party GNOME Shell 45+ ESM extension ([`noble@iamkidus.et`](integrations/gnome)) (see [docs/GNOME_COMPATIBILITY.md](docs/GNOME_COMPATIBILITY.md)), plus legacy [Argos](integrations/argos/noble.1m.sh) and [Executor](integrations/executor/README.md) integrations.
- [`packaging/`](packaging): Default `systemd` `environment.d` file ([`60-noble.conf`](packaging/environment.d/60-noble.conf)), user-level [`install.sh`](packaging/install.sh), and safe [`uninstall.sh`](packaging/uninstall.sh).

## Quick Start

### One-line remote install (`raw.githubusercontent.com`)

Requires `cargo` (Rust toolchain) and `git` (or `curl` + `tar`):

```bash
curl -fsSL https://raw.githubusercontent.com/KidusAlemayehu/noble/main/packaging/install.sh | bash
```

Pass installer flags (for example, also building the optional GTK4 app):

```bash
curl -fsSL https://raw.githubusercontent.com/KidusAlemayehu/noble/main/packaging/install.sh | bash -s -- --with-ui
```

### Local clone & install

```bash
git clone https://github.com/KidusAlemayehu/noble.git
cd noble
make release
./packaging/install.sh            # or: make install
```

To also build and install the optional GTK4/Libadwaita app locally:

```bash
./packaging/install.sh --with-ui
```

On GNOME Wayland, newly installed extensions are discovered when a new graphical session starts:
1. Log out and log back in (required once on first install).
2. Run `make enable-gnome` (or `gnome-extensions enable noble@iamkidus.et`).

No root privileges, `.env` files, third-party GNOME extensions, or persistent background daemon are required. Existing user modifications in `60-noble.conf` are preserved on upgrade.

## macOS (`v0.2.0` Apple Silicon)

Install on macOS 13.0 (Ventura) or newer using the same one-line installer (downloads `Noble.app` into `/Applications` or `~/Applications` without requiring Rust/Xcode on Apple Silicon; pass `--from-source` to build locally):

```bash
curl -fsSL https://raw.githubusercontent.com/KidusAlemayehu/noble/main/packaging/install.sh | bash
```

Or download `Noble-v0.2.0-macos-arm64-adhoc.zip` manually from the [v0.2.0 GitHub Release](https://github.com/KidusAlemayehu/noble/releases/tag/v0.2.0), or build locally with Xcode + Rust:

```bash
rustup target add aarch64-apple-darwin
./apps/noble-macos/scripts/build_app.sh aarch64-apple-darwin
open apps/noble-macos/dist/Noble.app
```

Note: Release `.app` builds are currently ad-hoc signed (not Apple Developer ID notarized). On first launch after downloading, right-click `Noble.app` -> **Open** (or run `xattr -cr Noble.app`). See [apps/noble-macos/README.md](apps/noble-macos/README.md) for Swift tests and details.

## Make Targets

- `make build`: Compile workspace crates in debug mode.
- `make release`: Build LTO-optimized, stripped release binaries (`opt-level = "z"`, `panic = "abort"`).
- `make test`: Run Rust workspace tests and automated GJS extension tests (`make test-gnome`).
- `make install`: Build release binary and install `noble`, default `60-noble.conf` (if absent), and `noble@iamkidus.et`.
- `make install-gnome`: Install only the first-party GNOME Shell extension into `~/.local/share/gnome-shell/extensions/noble@iamkidus.et/`.
- `make enable-gnome`: Enable `noble@iamkidus.et` via `gnome-extensions` (prompts to re-login if Wayland has not discovered it yet).
- `make disable-gnome`: Disable `noble@iamkidus.et`.
- `make uninstall`: Disable and remove `noble@iamkidus.et`, remove `noble` binary (and legacy Argos script if present), while preserving `60-noble.conf` (pass `./packaging/uninstall.sh --purge-config` to delete verified Noble config).
- `make benchmark`: Measure release binary size, cold/warm execution latency, peak RSS, and conversion throughput.
- `make benchmark-gnome`: Compare direct `Gio.Subprocess`, systemd D-Bus + `Gio.Subprocess`, and transient `systemd-run` execution latency.
- `make build-ui`: Compile the separate `noble-ui` GTK4/Libadwaita binary.

## CLI Usage

```bash
noble today
noble date 2026-12-08
noble date --ethiopian 2019-03-29
noble month 2019 13
noble holidays 2019
noble convert 2026-12-08 --to eth
noble convert --from eth 2019-13-06
noble --json today
noble --json month
noble events list
noble events add --title "Team Sync" --date 2019-04-14 --time 09:30 --repeat weekly --remind 15
noble reminders upcoming 168
noble reminders dispatch --dry-run
noble --locale am --numerals arabic today   # Amharic month names with Arabic digits
noble --version
```

Explicit CLI flags (`--locale`, `--numerals`, `--timezone`, `--format`, `--time`/`--no-time`, `--holidays`/`--no-holidays`, `--limit`) override `NOBLE_*` environment variables without mutating the process environment. `NOBLE_LOCALE` and `NOBLE_NUMERALS` are independent (so `am` + `arabic` or `en` + `geez` both work, and both the GNOME Shell popup and `noble-ui` include live toggles between Ge'ez and Arabic numerals).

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
