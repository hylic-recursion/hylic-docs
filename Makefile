.PHONY: test test-ci hylic-docs-check-anchors hylic-docs-build hylic-docs-serve hylic-docs-open

# Accept new snapshots during dev; CI runs without --accept (test-ci).
test:
	@cargo insta test --accept --lib $(if $(HYLIC_DOCS_TEST_FILTER),-- $(HYLIC_DOCS_TEST_FILTER))

# Strict — no auto-accept; snapshot mismatches fail.
test-ci:
	@cargo insta test --lib

hylic-docs-check-anchors:
	@bash scripts/check-anchors.bash

hylic-docs-build: hylic-docs-check-anchors
	@cd book && mdbook build

hylic-docs-serve: hylic-docs-build
	@fuser -k 8321/tcp 2>/dev/null || true
	@cd target/book && python3 -m http.server 8321

hylic-docs-open: hylic-docs-build
	@xdg-open target/book/index.html
