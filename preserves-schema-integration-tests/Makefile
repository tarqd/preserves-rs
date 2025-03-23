all:
	@echo please use cargo

test-schema.prb: test-schema.prs

sample-output: test-schema.prb
	cargo run -p preserves-schema -- \
		--prefix crate::gen \
		--rustfmt-skip \
		-o $(CURDIR)/sample-output \
		./test-schema.prb

clean:
	rm -rf sample-output

%.prb: %.prs
	preserves-schemac .:$< > $@
