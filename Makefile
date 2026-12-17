.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1259 demo
serve: build
	./bin/ara1259 serve
grafico: build
	./bin/ara1259 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1259 grafico /tmp/ara1259-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1259-grafico-check.svg
	./bin/ara1259 demo > /dev/null
	./bin/ara1259 simulate exemplo/cenario.json > /dev/null
clean:
	cargo clean
