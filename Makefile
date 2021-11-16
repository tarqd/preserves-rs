# Use cargo release to manage publication and versions etc.
#
#   cargo install cargo-release

all:
	cargo build --all-targets

x86_64-binary: x86_64-binary-release

x86_64-binary-release:
	cross build --target=x86_64-unknown-linux-musl --release --all-targets

armv7-binary: armv7-binary-release

armv7-binary-release:
	cross build --target=armv7-unknown-linux-musleabihf --release --all-targets

aarch64-binary: aarch64-binary-release

aarch64-binary-release:
	cross build --target=aarch64-unknown-linux-musl --release --all-targets

test:
	cargo test

test-all:
	cargo test --all-targets

# Try
#
#   make release-minor
#
# to check things, and
#
#   make release-minor RELEASE_DRY_RUN=
#
# to do things for real.

RELEASE_DRY_RUN=--dry-run
release-%:
	PUBLISH_GRACE_SLEEP=15 cargo release \
		$(RELEASE_DRY_RUN) \
		-vv --no-dev-version --exclude-unchanged \
		--dependent-version=upgrade \
		$*
