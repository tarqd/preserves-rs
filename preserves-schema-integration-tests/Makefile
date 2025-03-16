all:
	@echo please use cargo

test-schema.prb: test-schema.prs

%.prb: %.prs
	preserves-schemac .:$< > $@
