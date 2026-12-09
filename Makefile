# Checks of this mod, and its WebAssembly build (`make wasm`). The shipping is craftorio-launcher's `make horizon-mods`;
# a tag v<version> publishes the package on GitHub (.github/workflows/release.yml).
.PHONY: hooks check wasm
hooks:
	git config core.hooksPath .githooks

check:
	scripts/max-lines.sh
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings
	cargo test

# The WebAssembly package: OUT/appleskin.hmod, built against ../horizon (scripts/wasm-build.sh copies the mod into
# ../horizon/target/craftorio-mods/; this checkout stays as it is). scripts/ci-sources.sh fetches ../horizon
# (upstream Horizon at HORIZON_UPSTREAM_COMMIT, as the release workflow builds it).
wasm:
	@test -n "$(OUT)" || { echo "usage: make wasm OUT=<folder>"; exit 2; }
	scripts/wasm-build.sh ../horizon . $(OUT)
