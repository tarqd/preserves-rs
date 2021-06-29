all:
	@echo please use cargo

regenerate:
	cargo run -- \
		--prefix crate::gen \
		--support-crate crate \
		-o $(CURDIR)/src/gen \
		../../../schema/schema.bin
