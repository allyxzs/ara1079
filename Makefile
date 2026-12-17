.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1079 demo
serve: build
	./bin/ara1079 serve
grafico: build
	./bin/ara1079 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1079 grafico /tmp/ara1079-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1079-grafico-check.svg
	./bin/ara1079 demo > /dev/null
	./bin/ara1079 simulate exemplo/cenarios.json > /dev/null
clean:
	cargo clean
