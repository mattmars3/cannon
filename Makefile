.PHONY: build

# TODO: add a build-client, build-server, install-client, and install-server

build:
	cargo build --release --bins

install:
	sudo ./scripts/install_linux_systemd.sh

clean:
	rm -r target
