SHELL := /bin/sh
CARGO ?= cargo
NPM ?= npm
DOT ?= dot
BIN ?= ./target/release/parallax-range
RUN_DIR ?= ./runs

.PHONY: bootstrap doctor build test demo serve replay acceptance verify neg-controls render-captures bench blind-play docs release clean

bootstrap:
	@echo "Checking required toolchains..."
	@$(CARGO) --version
	@rustc --version
	@node --version
	@$(NPM) --version
	@$(DOT) -V
	@if [ -f web/package.json ]; then cd web && $(NPM) install --no-audit --no-fund; fi

doctor:
	@$(CARGO) run --release -p pr-cli -- doctor

build:
	@if [ -f web/package.json ] && [ -d web/node_modules ]; then cd web && $(NPM) run build; fi
	$(CARGO) build --workspace --release

test:
	$(CARGO) test --workspace
	@if [ -f web/package.json ] && [ -d web/node_modules ]; then cd web && $(NPM) run typecheck; fi

demo: build
	$(BIN) demo --out $(RUN_DIR)/demo

serve: build
	$(BIN) serve --host 127.0.0.1 --port 8788

replay: build
	$(BIN) replay --bundle $(RUN_DIR)/demo/finale_exact_replay.json

acceptance: build
	$(BIN) acceptance --out $(RUN_DIR)/acceptance

verify: build
	$(BIN) verify --bundle $(RUN_DIR)/acceptance --run-negative-controls

neg-controls: build
	$(BIN) neg-controls --bundle $(RUN_DIR)/acceptance --out $(RUN_DIR)/neg_controls.json

render-captures: build
	$(BIN) render --all-chapters --out $(RUN_DIR)/captures

bench: build
	$(BIN) bench --out $(RUN_DIR)/bench

blind-play: build
	$(BIN) blind-play --seeds 5 --out $(RUN_DIR)/blind_play

docs:
	@echo "Rendering Graphviz diagrams..."
	@for f in docs/diagrams/*.dot; do \
		if [ -f "$$f" ]; then \
			$(DOT) -Tsvg "$$f" -o "$${f%.dot}.svg"; \
			$(DOT) -Tpng "$$f" -o "$${f%.dot}.png"; \
		fi; \
	done

release: test docs acceptance
	$(MAKE) verify
	@echo "Release verification pipeline completed."

clean:
	$(CARGO) clean
	rm -rf $(RUN_DIR) web/dist dist_pkg
