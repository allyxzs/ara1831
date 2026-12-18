.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1831 demo
serve: build
	./bin/ara1831 serve
grafico: build
	./bin/ara1831 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1831 grafico /tmp/ara1831-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1831-grafico-check.svg
	./bin/ara1831 demo > /dev/null
	./bin/ara1831 route exemplo/plano.json > /dev/null
clean:
	cargo clean
