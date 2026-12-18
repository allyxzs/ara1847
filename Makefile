.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1847 demo
serve: build
	./bin/ara1847 serve
grafico: build
	./bin/ara1847 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1847 grafico /tmp/ara1847-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1847-grafico-check.svg
	./bin/ara1847 demo > /dev/null
	./bin/ara1847 guide exemplo/rides.json > /dev/null
clean:
	cargo clean
