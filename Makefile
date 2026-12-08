.PHONY: build release test test-gnome install install-gnome enable-gnome disable-gnome install-argos uninstall build-ui benchmark benchmark-gnome clean

CARGO := cargo
RELEASE_BIN := target/release/noble
EXT_UUID := noble@iamkidus.et

build:
	$(CARGO) build --workspace

release:
	$(CARGO) build --release --workspace

test:
	$(CARGO) test --workspace
	$(MAKE) test-gnome

test-gnome:
	gjs -m tests/gnome/test_extension_core.js

install: release
	./packaging/install.sh --binary "$(RELEASE_BIN)" --with-gnome

install-gnome:
	./packaging/install.sh --gnome-only

enable-gnome:
	@if ! gnome-extensions info "$(EXT_UUID)" >/dev/null 2>&1; then \
		echo "GNOME Shell has not discovered '$(EXT_UUID)' yet."; \
		echo "On Wayland, log out and log back in first, then re-run 'make enable-gnome'."; \
		exit 1; \
	fi
	@gnome-extensions enable "$(EXT_UUID)"
	@gnome-extensions info "$(EXT_UUID)"

disable-gnome:
	@gnome-extensions disable "$(EXT_UUID)"

install-argos: release
	./packaging/install.sh --binary "$(RELEASE_BIN)" --no-gnome --with-argos

uninstall:
	./packaging/uninstall.sh

build-ui:
	$(CARGO) build --manifest-path apps/noble-ui/Cargo.toml

benchmark: release
	@echo "=== Binary Size ==="
	@ls -lh "$(RELEASE_BIN)"
	@echo "=== Cold & Warm Execution Latency + Peak RSS ==="
	@python3 -c 'import subprocess, time, statistics; cold0 = time.perf_counter(); subprocess.run(["$(RELEASE_BIN)", "today"], stdout=subprocess.DEVNULL, check=True); cold_ms = (time.perf_counter()-cold0)*1000; times = []; [times.append((lambda t0: (subprocess.run(["$(RELEASE_BIN)", "today"], stdout=subprocess.DEVNULL, check=True), (time.perf_counter()-t0)*1000)[1])(time.perf_counter())) for _ in range(25)]; rss = subprocess.check_output(["python3", "-c", "import resource, subprocess; subprocess.run([\"$(RELEASE_BIN)\", \"today\"], stdout=subprocess.DEVNULL, check=True); print(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)"]).decode().strip(); print(f"cold={cold_ms:.2f}ms warm_min={min(times):.2f}ms warm_median={statistics.median(times):.2f}ms warm_max={max(times):.2f}ms peak_rss={rss} KiB")'
	@echo "=== Calendar Conversion Throughput ==="
	@$(CARGO) run --release -p noble-core --example bench_conversions

benchmark-gnome: release
	gjs -m tests/gnome/bench_execution.js

clean:
	$(CARGO) clean
