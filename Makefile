# ARA 643 — Assinatura Digital
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara643 demo

serve: build
	./bin/ara643 serve

grafico: build
	./bin/ara643 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara643 grafico /tmp/grafico-643.svg
	diff assets/grafico.svg /tmp/grafico-643.svg

clean:
	cargo clean
