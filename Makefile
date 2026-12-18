.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1843 demo
serve: build
	./bin/ara1843 serve
grafico: build
	./bin/ara1843 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1843 grafico /tmp/ara1843-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1843-grafico-check.svg
	./bin/ara1843 demo > /dev/null
	./bin/ara1843 plan exemplo/routes.json > /dev/null
clean:
	cargo clean
