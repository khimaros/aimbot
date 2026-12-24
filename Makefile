# the project venv goes in front of PATH for every target, because a shell on
# mise's SHIM mode gets the tool version from the shim and none of mise.toml's
# [env], and a shell with somebody else's venv already activated gets that one
# first. mise.toml does the same for an interactive shell; doing it here too is
# what makes `make` mean the same thing in a plain `sh -c` and in a terminal.
export PATH := $(CURDIR)/.venv/bin:$(PATH)

# the pinned rust and its wasm target, whatever other rust is on PATH
CARGO := mise exec -- cargo

# what `make setup` fetches again (uv sync --frozen)
CLEAN_DEPS := .venv

# default target: build the native CLI binary and the wasm module
build: bin wasm
.PHONY: build

help:
	@echo "to install the toolchain this repo runs on, run 'make setup'"
	@echo "to build the aimbot binary and wasm module, run 'make' (or 'make build')"
	@echo "to check the registry, run 'make lint'"
	@echo "to rebuild docs/models.md from research/data, run 'make tables'"
	@echo "to rebuild the usecase rollup, run 'make usecase'"
	@echo "to re-derive sampler provenance, run 'make samplers'"
	@echo "to re-derive llama.cpp support, run 'make runtime'"
	@echo "to run the steps that ask a model, run 'make llm'"
	@echo "to decide what they proposed, run 'make llm-review' ('make llm-report' just lists)"
	@echo "to refresh published quant sweeps, run 'make curves'"
	@echo "to account for every written sentence, run 'make prose'"
	@echo "to rebuild the github pages viewer, run 'make site'"
	@echo "to regenerate docs/media/hero.webp from the built dashboard, run 'make media'"
	@echo "to query the roster from a terminal, run 'target/release/aimbot --list'"
	@echo "to build the aimbot binary (queries + host commands), run 'make bin'"
	@echo "to test the viewer end to end, run 'make test-e2e'"
	@echo "to run the whole research sweep, run 'make sweep'"
	@echo "to see what a sweep left for a human, run 'make sweep-report'"
	@echo "to check everything before committing, run 'make precommit'"
	@echo "to bump Cargo.toml + Cargo.lock for a release (file-only), run 'make bump [LEVEL=minor|patch|major] [VERSION=X.Y.Z]'"
	@echo "to package local release archive + data payloads + SHA256SUMS into dist/, run 'make release'"
	@echo "to drop python caches and .venv, run 'make clean' (or 'make clean-build', 'make clean-intermediates', 'make clean-deps')"
	@echo "to drop gguf header scratch nothing will ask for again, run 'make clean-data'"
.PHONY: help

# every script here is `#!/usr/bin/env python3`, so which interpreter runs is
# decided by PATH -- including by whatever venv somebody left activated in the
# shell they typed `make lint` into, which fails three files later inside
# `import yaml` with no hint that the fix is one command. check the python that
# is about to be used and say what to do about it.
.venv/bin/python: pyproject.toml uv.lock
	mise exec -- uv sync --frozen

deps: .venv/bin/python
	@python3 -c "import yaml, jinja2" 2>/dev/null || { \
	  echo "python3 at $$(command -v python3) has no pyyaml/jinja2."; \
	  echo "run 'make setup'."; exit 1; }
.PHONY: deps

# the toolchain in mise.toml and the two packages in pyproject.toml, into .venv.
# `mise install` takes the versions; `uv sync --frozen` installs exactly what
# uv.lock pins, so a setup on a second machine cannot drift from the first.
setup:
	mise install
	mise exec -- uv sync --frozen
	@echo "done. 'make lint' works from any shell now; mise.toml does the same for"
	@echo "an interactive one, once the mise hook is loaded."
.PHONY: setup

serve:
	python -m http.server -d ./docs/
.PHONY: serve

# wasm target shared by lint and site so precommit never compiles it twice
wasm:
	$(CARGO) build --release --quiet -p aimbot-wasm --target wasm32-unknown-unknown
.PHONY: wasm

lint: deps bin wasm
	./scripts/run-parallel --jobs 8 \
	  "./scripts/models-validate" \
	  "./scripts/resolve-turns --check" \
	  "./scripts/resolve-samplers --check" \
	  "./scripts/resolve-runtime --check" \
	  "./scripts/resolve-readout --check" \
	  "research::./fetch-quant-sweeps --check" \
	  "./research/refresh-tables --check" \
	  "research::./analyze-usecase --check" \
	  "research::./analyze-usecase --check-citations" \
	  "./scripts/build-viewer --check" \
	  "$(CARGO) fmt --check" \
	  "$(CARGO) clippy --release --all-targets --quiet -- -D warnings"
.PHONY: lint

# the `aimbot` binary, with docs/runtime.json embedded as it is on disk now
bin:
	$(CARGO) build --release
	@echo "built target/release/aimbot"
.PHONY: bin

tables: bin
	./research/refresh-tables
.PHONY: tables

ids:
	./scripts/resolve-ids --write
.PHONY: ids

# published per-quant quality sweeps, where a quantizer measured their own work
curves:
	cd research && ./fetch-quant-sweeps
.PHONY: curves

# what each sampling profile's numbers still agree with
samplers:
	./scripts/resolve-samplers --write
.PHONY: samplers

turns:
	cd research && ./analyze-chat-templates --json data/template-probes.json
	./scripts/resolve-turns --write
.PHONY: turns

# which llama.cpp release loads each model, from llama.cpp's own history
runtime:
	cd research && ./fetch-llama-support
	./scripts/resolve-runtime --write
.PHONY: runtime

# the steps that ask a model rather than a source. both skip themselves unless
# AIMBOT_LLM_URL/MODEL/KEY are set, so this is a no-op on a machine with nothing
# listening. neither writes a fact: see research/llm.py and CONTRIBUTING.md.
llm:
	cd research && ./propose --check
	cd research && ./propose
	cd research && ./score-sentiment
	cd research && ./score-youtube-reviews
.PHONY: llm

# decide the proposals: shows the evidence for each and records the answer, so
# a row you have looked at never comes back
llm-review:
	cd research && ./propose --review
.PHONY: llm-review

# what the llm steps proposed last time, without asking anything
llm-report:
	cd research && ./propose --report
	cd research && ./score-sentiment --report
.PHONY: llm-report

# every written sentence in the repository, on five surfaces. `prose` reports
# what is wrong with what is there; the per-surface targets draft replacements
# and write nothing. see research/prose.py for the inventory.
prose:
	cd research && ./write-prose --list
	cd research && ./write-prose --check
.PHONY: prose

prose-usecase:
	cd research && ./write-prose --surface usecase --stale
.PHONY: prose-usecase

prose-registry:
	cd research && ./write-prose --surface registry-note
.PHONY: prose-registry

# the per-model rollup every measurement lands in. sentiment first, because
# usecase joins it.
usecase:
	cd research && ./analyze-task-mentions --json data/sentiment.json
	cd research && ./analyze-usecase
.PHONY: usecase

site: wasm
	./scripts/build-viewer
.PHONY: site

# deterministic 1280x800 dark-mode dashboard screenshot into docs/media/hero.webp
media: deps site
	mise exec -- uv run --with playwright python ./scripts/capture-media
.PHONY: media

# run the independent test suites concurrently once binaries and docs are built
test-suites:
	AIMBOT_NO_BUILD=1 AIMBOT_NO_CACHED_DATA=1 ./scripts/run-parallel --jobs 8 \
	  "./tests/e2e" \
	  "./tests/collectors" \
	  "$(CARGO) test --release --quiet" \
	  "./tests/generate" \
	  "./tests/validate" \
	  "./tests/cache" \
	  "./tests/clients" \
	  "./tests/query" \
	  "./tests/data" \
	  "./tests/media" \
	  "./tests/release_workflow"
.PHONY: test-suites

# the page shipped, booted under node against the real data.json. it needs the
# built docs/, so build them first rather than testing a stale copy.
test-e2e: deps bin site test-suites
.PHONY: test-e2e

test: test-e2e
.PHONY: test

# the whole research sweep: collect, derive, build, check, then the punch list
sweep: deps
	./scripts/sweep
.PHONY: sweep

# what the last sweep found that only a human can decide
sweep-report:
	./scripts/sweep --report
.PHONY: sweep-report

# lint already built bin + wasm and verified docs/ via build-viewer --check, so
# precommit runs test-suites directly without rebuilding bin and site a second time
precommit: lint test-suites
.PHONY: precommit

# file-only version bump (no git mutations); defaults to minor (patch -> 0)
LEVEL ?= minor
VERSION ?=
bump:
	./scripts/bump --level "$(LEVEL)" $(if $(VERSION),--version "$(VERSION)")
.PHONY: bump

# forge-portable local release archive + data payloads + SHA256SUMS into dist/
release: build
	@set -eu; \
	ver="$$(mise exec -- python3 -c 'import tomllib; print(tomllib.load(open("Cargo.toml","rb"))["workspace"]["package"]["version"])')"; \
	target="$$(mise exec -- rustc -vV | awk '/^host:/{print $$2}')"; \
	name="aimbot-v$${ver}-$${target}"; \
	rm -rf dist; \
	mkdir -p "dist/$${name}"; \
	cp target/release/aimbot LICENSE README.md "dist/$${name}/"; \
	tar -C dist -czf "dist/$${name}.tar.gz" "$${name}"; \
	rm -rf "dist/$${name}"; \
	cp docs/data.json docs/runtime.json dist/; \
	(cd dist && LC_ALL=C sha256sum aimbot-* data.json runtime.json > SHA256SUMS); \
	echo "packaged dist/$${name}.tar.gz + data.json + runtime.json + SHA256SUMS"
.PHONY: release

clean: clean-build clean-deps
.PHONY: clean

# python's bytecode caches, build outputs, and dist staging
clean-build:
	find . -name __pycache__ -not -path './.venv/*' -prune -exec rm -rf {} +
	rm -rf target dist .ruff_cache .pytest_cache research/.dashboard*.js research/.dash-*.json
.PHONY: clean-build

# drop heavy cargo/python build intermediates while keeping final release binaries
clean-intermediates:
	find . -name __pycache__ -not -path './.venv/*' -prune -exec rm -rf {} +
	rm -rf .ruff_cache .pytest_cache target/debug research/.dashboard*.js research/.dash-*.json \
	  target/*/deps target/*/incremental target/*/build target/*/.fingerprint target/*/examples \
	  target/*/*/deps target/*/*/incremental target/*/*/build target/*/*/.fingerprint target/*/*/examples
.PHONY: clean-intermediates

clean-deps:
	rm -rf $(CLEAN_DEPS)
.PHONY: clean-deps

# scratch only. the gguf headers fetch-gguf-tensors downloaded are most of
# research/.cache and are never read twice: a rung already in the capture is
# skipped without a request, so nothing here is fetched again until a NEW rung
# is asked for. every other cache body is what an etag revalidates against,
# and removing those turns the next sweep's 304s back into downloads, so no
# target touches them
clean-data:
	find research/.cache -maxdepth 1 -name 'gtensors-*' -delete 2>/dev/null || true
.PHONY: clean-data
