set shell := ["bash", "-cu"]

helper_src := "helper/dialog-helper.swift"
helper_bin := "helper/dialog-helper"

default: build

build-helper:
	command -v swiftc >/dev/null
	swiftc {{helper_src}} -o {{helper_bin}}

build: build-helper
	cargo build

test: build-helper
	cargo test

run *args: build-helper
	cargo run -- {{args}}

check: build-helper
	cargo fmt --check
	cargo test
