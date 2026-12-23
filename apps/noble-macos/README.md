# Noble for macOS

Native macOS menu-bar utility and calendar application written in SwiftUI and AppKit, powered directly by [`crates/noble-ffi`](../../crates/noble-ffi) and [`crates/noble-core`](../../crates/noble-core).

## Architecture

- **`crates/noble-core`**: Single source of truth for Ethiopian/Gregorian conversion, Ge'ez numerals, Ethiopian 12-hour clock, fixed holidays, Bahire Hasab computus, and fasting periods (`#![forbid(unsafe_code)]`).
- **`crates/noble-ffi`**: C-compatible static library (`libnoble_ffi.a`) exporting versioned JSON operations (`noble_execute_json`, `noble_free_string`, `noble_ffi_schema_version`, `noble_ffi_version`).
- **`apps/noble-macos`**:
  - `Native/include/`: `noble_ffi.h` and `module.modulemap` (`CNobleFFI`).
  - `Noble/Models/`: `Codable` domain DTOs (`NobleModels.swift`) and `UserDefaults`-backed configuration (`PreferencesStore.swift`).
  - `Noble/Services/`: `NobleEngineClient` (async FFI bridge), `NobleStateController` (clock/midnight/event/reminder synchronization), `ReminderNotificationScheduler` (`UNUserNotificationCenter`), and `LaunchAtLoginService` (`SMAppService.mainApp`).
  - `Noble/Views/`:
    - `MenuBar/MenuBarPopoverView.swift`: Primary menu-bar experience (`MenuBarExtra` `.window` style).
    - `Calendar/CalendarWindowView.swift`, `CalendarGridView.swift`, & `EventEditorSheet.swift`: Native full calendar window with toolbar controls, personal event creation/editing, date selection inspector, and Pagume support.
    - `Settings/SettingsView.swift`: Tabbed native macOS Settings (`General`, `Calendar`, `Clock & Holidays`, `Menu Bar`, `Reminders`), opened via a dedicated `Settings` window.
  - `Noble/Support/WindowActivationCoordinator.swift`: Selective AppKit coordinator managing `.accessory` vs `.regular` activation policy and appearance overrides.

## Requirements

- macOS **13.0 (Ventura)** or later (primary target: Apple Silicon `aarch64-apple-darwin`)
- Xcode 15+ (or Swift 5.9+ toolchain with macOS SDK)
- Rust toolchain (`rustup target add aarch64-apple-darwin`)

## Development Setup & Build Commands

Run on macOS from the repository root or `apps/noble-macos`:

1. **Install Rust Apple Silicon target (first time):**

   ```bash
   rustup target add aarch64-apple-darwin
   ```

2. **Compile `noble-ffi` for macOS and stage `Native/lib/libnoble_ffi.a`:**

   ```bash
   ./apps/noble-macos/scripts/build_rust_ffi.sh aarch64-apple-darwin
   ```

3. **Run Swift unit and FFI integration tests:**

   ```bash
   cd apps/noble-macos
   swift test
   ```

4. **Open in Xcode or run from CLI:**

   ```bash
   open apps/noble-macos/Package.swift
   # or:
   cd apps/noble-macos && swift run Noble
   ```

5. **Package `Noble.app`:**

   ```bash
   ./apps/noble-macos/scripts/build_app.sh aarch64-apple-darwin
   # Output: apps/noble-macos/dist/Noble.app
   ```

## Signing, Notarization & Distribution

- Without `CODESIGN_IDENTITY`, `build_app.sh` performs local ad-hoc signing (`codesign --sign -`).
- For public distribution outside your own machine:
  1. Sign with a Developer ID Application certificate (`CODESIGN_IDENTITY="Developer ID Application: ..." ./apps/noble-macos/scripts/build_app.sh aarch64-apple-darwin`).
  2. Archive with `ditto -c -k --keepParent apps/noble-macos/dist/Noble.app Noble.zip`.
  3. Submit via `xcrun notarytool submit Noble.zip --keychain-profile ... --wait` and staple via `xcrun stapler staple apps/noble-macos/dist/Noble.app`.
- **No public release, Developer ID signature, or notarization has been performed yet.**

## Verification Status & Known Limitations

- **Verified on Linux (`x86_64-unknown-linux-gnu`)**: `crates/noble-core` and `crates/noble-ffi` compile cleanly with zero clippy warnings and pass all Rust FFI ownership, JSON schema, error handling, and calendar tests.
- **Verified on GitHub Actions `macos-latest` (Apple Silicon)**: `libnoble_ffi.a` compilation, `swift test` (`NobleTests`), and `Noble.app` bundling (`build_app.sh`) passed in CI (`49085500846`) and are published as an ad-hoc build in `v0.2.0`. Interactive GUI verification on a physical Mac desktop is still recommended before public notarized release.
- **Intel (`x86_64-apple-darwin`) untested**: Universal / Intel bundling scripts are provided as a starting point, but Intel support is unverified until built and tested on an `x86_64-apple-darwin` target.
- **Launch at Login (`SMAppService.mainApp`)**: Requires running from a bundled `Noble.app` rather than an unbundled `swift run` binary.
