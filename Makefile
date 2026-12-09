.DEFAULT_GOAL := help

DOCKER ?= docker
DOCKER_CONTEXT ?= .
DOCKERFILE ?= docker/agent-dev/Dockerfile
DOCKER_IMAGE ?= cognix-dev
DOCKER_TAG ?= latest
DOCKER_REGISTRY ?=
DOCKER_BUILD_ARGS ?=
DOCKER_REF = $(if $(DOCKER_REGISTRY),$(DOCKER_REGISTRY)/,)$(DOCKER_IMAGE):$(DOCKER_TAG)

.PHONY: help build run dev run-tui bundle package package-check test test-unit test-doc test-scripts fmt fmt-check fix clippy clippy-fix lint lint-ps lint-shell presubmit bootstrap free-space check schema licenses licenses-check install-deps install-channel-config wasm-build wasm-run wasm-check web-build bench-build doc clean docker-build docker-push docker docker-agent docker-linux

BUNDLE_ARGS ?=
WASM_ARGS ?=
BENCH_ARGS ?=
TUI_ARGS ?=
SCHEMA_OUT ?= target/settings_schema.json
CHANNEL ?=

help:
	@printf 'Available targets:\n'
	@printf '  build        Build the workspace\n'
	@printf '  run          Build and run Cognix (plain cargo run)\n'
	@printf '  dev          Run Cognix via script/run (channel-aware)\n'
	@printf '  run-tui      Run local cognix_tui build (script/run-tui)\n'
	@printf '  bundle       Bundle the main app\n'
	@printf '  package      Build distributable bundle (script/bundle)\n'
	@printf '  package-check  Check bundle compilation without packaging\n'
	@printf '  wasm-build   Build the WASM bundle (script/wasm/bundle)\n'
	@printf '  wasm-run     Build WASM bundle and serve it locally\n'
	@printf '  wasm-check   Check WASM compilation only\n'
	@printf '  web-build    Build web app (WASM + SPA) for CHANNEL\n'
	@printf '  schema       Generate settings JSON schema\n'
	@printf '  licenses     Generate third-party licenses report\n'
	@printf '  licenses-check  Verify deny.toml/about.toml license sync\n'
	@printf '  install-deps Install cargo-managed build dependencies\n'
	@printf '  install-channel-config  Install pinned cognix-channel-config\n'
	@printf '  bench-build  Benchmark build times (BENCH_ARGS=profiles)\n'
	@printf '  doc          Build workspace documentation\n'
	@printf '  test         Run all tests (nextest, v2 completer, doc tests)\n'
	@printf '  test-unit    Run workspace tests with nextest\n'
	@printf '  test-doc     Run doc tests\n'
	@printf '  test-scripts Run script/ test scripts\n'
	@printf '  fmt          Format Rust code\n'
	@printf '  fmt-check    Check Rust formatting\n'
	@printf '  fix          Auto-fix formatting (cargo fmt + clang-format)\n'
	@printf '  clippy       Run clippy across the workspace\n'
	@printf '  clippy-fix   Auto-fix clippy warnings\n'
	@printf '  lint         Run clippy, clang-format, and wgslfmt checks\n'
	@printf '  lint-ps      Run PSScriptAnalyzer (requires pwsh)\n'
	@printf '  lint-shell   Run ShellCheck on bundled shell scripts\n'
	@printf '  presubmit    Run all presubmit checks\n'
	@printf '  bootstrap    Run platform-specific setup\n'
	@printf '  free-space   Free disk space (toolcache, docker, caches)\n'
	@printf '  check        Run formatting and clippy checks\n'
	@printf '  clean        Remove build artifacts\n'
	@printf '  docker-build Build a dev image (override DOCKERFILE/DOCKER_IMAGE)\n'
	@printf '  docker-push  Push the built dev image\n'
	@printf '  docker       Build and push the dev image\n'
	@printf '  docker-agent Build and push docker/agent-dev\n'
	@printf '  docker-linux Build and push docker/linux-dev\n'
	@printf '\n'
	@printf 'Docker variables: DOCKER_CONTEXT, DOCKERFILE, DOCKER_IMAGE, DOCKER_TAG, DOCKER_REGISTRY, DOCKER_BUILD_ARGS\n'

build:
	cargo build --workspace

run:
	cargo run

bundle:
	cd app && cargo bundle --bin cognix

dev:
	./script/run

run-tui:
	./script/run-tui $(TUI_ARGS)

package:
	./script/bundle $(BUNDLE_ARGS)

package-check:
	./script/bundle --check-only $(BUNDLE_ARGS)

wasm-build:
	./script/wasm/bundle $(WASM_ARGS)

wasm-run:
	./script/wasm/run

wasm-check:
	./script/wasm/bundle --check-only $(WASM_ARGS)

web-build:
	./script/web/build $(CHANNEL)

schema:
	cargo run --bin generate_settings_schema -- $(if $(CHANNEL),--channel $(CHANNEL),) $(SCHEMA_OUT)

licenses:
	cargo about generate --workspace -c about.toml -o target/THIRD_PARTY_LICENSES.txt about.hbs

licenses-check:
	./script/check_license_config_sync

install-deps:
	./script/install_cargo_build_deps

install-channel-config:
	./script/install_channel_config

bench-build:
	./script/bench-build.sh $(BENCH_ARGS)

doc:
	cargo doc --workspace --no-deps

test: test-unit test-doc
	cargo nextest run -p cognix_completer --features v2

test-unit:
	cargo nextest run --no-fail-fast --workspace --exclude command-signatures-v2

test-doc:
	cargo test --doc

test-scripts:
	./script/test_prepare_bundled_resources
	python3 ./script/test_factory_files_skill.py
	./script/test_cognixctrl_early_dispatch

fmt:
	./script/format

fmt-check:
	./script/format --check

fix:
	./script/format
	./script/run-clang-format.py -i -r --extensions 'c,h,cpp,m' ./crates/cognixui/src/ ./app/src/

clippy:
	cargo clippy --workspace --exclude cognix_completer --all-targets --all-features --tests -- -D warnings
	cargo clippy -p cognix_completer --all-targets --tests -- -D warnings

clippy-fix:
	cargo clippy --fix --allow-dirty --workspace --all-targets --all-features --tests -- -D warnings
	cargo clippy --fix --allow-dirty -p cognix_completer --all-targets --tests -- -D warnings

lint: clippy
	./script/run-clang-format.py -r --extensions 'c,h,cpp,m' ./crates/cognixui/src/ ./app/src/
	find . -name "*.wgsl" -exec wgslfmt --check {} +
	$(MAKE) lint-shell

lint-shell:
	./script/lint_shellcheck

lint-ps:
	@if command -v pwsh >/dev/null 2>&1; then \
		./script/lint_powershell -ci; \
	else \
		echo "pwsh not found; skipping PSScriptAnalyzer"; \
	fi

presubmit:
	./script/presubmit

bootstrap:
	./script/bootstrap

free-space:
	./script/free_disk_space

check: fmt-check clippy

clean:
	cargo clean

docker-build:
	$(DOCKER) build $(DOCKER_BUILD_ARGS) -f $(DOCKERFILE) -t $(DOCKER_REF) $(DOCKER_CONTEXT)

docker-push:
	$(DOCKER) push $(DOCKER_REF)

docker: docker-build docker-push

docker-agent: DOCKERFILE := docker/agent-dev/Dockerfile
docker-agent: DOCKER_IMAGE := cognix-agent-dev
docker-agent: docker

docker-linux: DOCKERFILE := docker/linux-dev/Dockerfile
docker-linux: DOCKER_IMAGE := cognix-linux-dev
docker-linux: docker
