all:
	@echo please use cargo

regenerate:
	cargo run -- -o $(CURDIR)/src --prefix schema ../../../schema/schema.bin > src/metaschema.rs.tmp
	mv src/metaschema.rs.tmp src/metaschema.rs
