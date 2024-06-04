__ignored__ := $(shell ./setup.sh)

# Use cargo release to manage publication and versions etc.
#
#   cargo install cargo-release

all:
	cargo build --all-targets

doc:
	cargo doc --workspace

x86_64-binary: x86_64-binary-release

x86_64-binary-release:
	CARGO_TARGET_DIR=target/target.x86_64 cross build --target=x86_64-unknown-linux-musl --release --all-targets

armv7-binary: armv7-binary-release

armv7-binary-release:
	CARGO_TARGET_DIR=target/target.armv7 cross build --target=armv7-unknown-linux-musleabihf --release --all-targets

aarch64-binary: aarch64-binary-release

aarch64-binary-release:
	CARGO_TARGET_DIR=target/target.aarch64 cross build --target=aarch64-unknown-linux-musl --release --all-targets

test:
	cargo test

test-all:
	cargo test --all-targets

ws-bump:
	cargo workspaces version \
		--no-global-tag \
		--individual-tag-prefix 'rust-%n@' \
		--allow-branch 'main' \
		--ignore-changes '../*'

ws-publish:
	cargo workspaces publish \
		--from-git

ci-release: x86_64-binary-release aarch64-binary-release armv7-binary-release
	rm -rf target/dist
	for arch in x86_64 aarch64 armv7; do \
		mkdir -p target/dist/$$arch; \
		cp -a target/target.$$arch/$$arch-unknown-linux-musl*/release/preserves-schema-rs target/dist/$$arch; \
		cp -a target/target.$$arch/$$arch-unknown-linux-musl*/release/preserves-tool target/dist/$$arch; \
	done
