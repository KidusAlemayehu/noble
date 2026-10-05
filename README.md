# Noble

Lightweight, memory-safe Ethiopian calendar engine, CLI, and GNOME desktop integration written in Rust.

## Architecture

- `crates/noble-core`: Pure Ethiopian calendar engine, Ge'ez numerals, Amharic/English localization, Ethiopian clock formatting, fixed holidays, Bahire Hasab computus, fasting periods, and Islamic holiday estimates. Zero runtime dependencies on environment variables, GNOME, GTK, or CLI parsing.
- `apps/noble-cli`: Fast, short-lived CLI consuming `noble-core` and reading OS-provided configuration via `typedenv`.
- `apps/noble-ui`: Separate GTK4/Libadwaita monthly calendar application consuming `noble-core`.
- `integrations/`: Thin GNOME panel integration scripts (`argos` and `executor` docs).
- `packaging/`: Default `systemd` `environment.d` configuration (`60-noble.conf`) and user-level install/uninstall scripts.
