# Architecture and Technical Assessment

## 1. Ethiopian Calendar Engine: Arithmetic JDN vs. ICU4X

- **Choice**: Zero-dependency arithmetic Julian Day Number (JDN) engine in `noble-core` as the primary production implementation, with `icu_calendar` (`2.4.0`) used in `[dev-dependencies]` for exhaustive cross-validation.
- **Trade-offs**:
  - `icu_calendar` is well-tested and CLDR-backed, but pulls ~30 transitive crates (`zerovec`, `icu_provider`, `icu_calendar_data`, `calendrical_calculations`, etc.), increasing compile times, binary size, and cold-start footprint.
  - The Ethiopian calendar is strictly arithmetic (12 months of 30 days, Pagume of 5 or 6 days with leap years when `year % 4 == 3`, epoch JDN `1724221` = 27 August 8 CE proleptic Gregorian). Using a pure JDN conversion keeps `noble-core` free of runtime dependencies and keeps the conversion engine isolated behind `EthiopianDate` / `GregorianDate` so the backing implementation remains replaceable.
  - Running `icu_calendar` in dev-tests gives independent verification across thousands of dates without penalizing the shipped binary.

## 2. Timezone and Clock Handling

- **Choice**: `noble-core::time` operates solely on civil wall-clock `(hour, minute, second)` values to compute the Ethiopian 12-hour 6-hour-offset clock and period (`ጠዋት`, `ቀን`, `ማታ`, `ሌሊት`). `noble-cli` handles system local time (`chrono::Local`) and explicit IANA timezone names (`chrono_tz::Tz`).
- **Trade-offs**: Keeping `chrono` and `chrono-tz` in `noble-cli` keeps `noble-core` dependency-free and decouples timezone resolution from Ethiopian clock arithmetic.

## 3. CLI Argument Parsing

- **Choice**: Lightweight `lexopt`-style / direct argument parser (`noble-cli/src/cli.rs`) over `clap` derive.
- **Trade-offs**: `clap` adds compile time, macro expansion, and binary size (~150-300 KB). For a small, fixed subcommand surface (`today`, `date`, `holidays`, `convert`, `--argos`, `--version`), a dedicated typed parser in `cli.rs` yields minimal binary size, predictable error messages, and sub-5ms cold start.

## 4. Environment Configuration (`typedenv` + `systemd environment.d`)

- **Choice**: `typedenv = { version = "0.2.1", default-features = false }` in `noble-cli`, fed by `systemd` user-session `environment.d` (`60-noble.conf`).
- **Trade-offs**: Disabling `typedenv`'s default `dotenv` feature guarantees no `.env` file discovery or parsing is compiled in, while retaining `typedenv::Loader`, `Cow<'static, str>` zero-allocation keys, `FromStr`-based domain validation, and multi-error collection.

## 5. Desktop Integration (Argos, Executor, GTK4/Libadwaita)

- **Choice**: Rust-generated Argos output (`noble --argos`) paired with a thin shell launcher (`integrations/argos/noble.1m.sh`), documented Executor compatibility, and a separate `apps/noble-ui` GTK4/Libadwaita crate outside the CLI dependency graph.
- **Trade-offs**: Keeping `apps/noble-ui` excluded from the default workspace build prevents GTK4/Libadwaita system header requirements (`gtk4.pc`, `libadwaita-1.pc`) from blocking CLI builds and keeps `noble-cli` free of GUI shared-library startup overhead.
