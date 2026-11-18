# GNOME Executor Integration

Noble works with the [Executor](https://extensions.gnome.org/extension/2932/executor/) GNOME Shell extension by emitting single-line or JSON output on demand.

## Recommended Executor Commands

Display the Ethiopian date in the top panel (compact format):

```bash
noble today --format medium --no-holidays
```

Include Ethiopian time alongside the date:

```bash
noble today --format medium --time --no-holidays
```

If `~/.local/bin` is not in GNOME Shell's `PATH`, specify the full binary path:

```bash
/home/YOUR_USER/.local/bin/noble today --format medium --no-holidays
```

## Refresh Interval

Set the Executor command interval to `60` seconds (or `30` seconds when `--time` is enabled).

## Environment Configuration

Executor child processes inherit the GNOME Shell process environment. After installing or editing `~/.config/environment.d/60-noble.conf`, refresh the systemd user environment (`systemctl --user daemon-reload`) and verify whether GNOME Shell inherited the variables (`tr '\0' '\n' < /proc/$(pgrep -u "$USER" -x gnome-shell)/environ | grep '^NOBLE_'`). A fresh graphical login is required for GNOME Shell itself to pick up new `environment.d` entries.
