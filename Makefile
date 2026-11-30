.PHONY: build

build:
	cargo build --release --bins

install:
	sudo ./scripts/install_linux_systemd.sh

clean:
	rm -r target
