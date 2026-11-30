all: build.sh
	@./build.sh

clean: clear.sh
	@./clear.sh

run: run.sh
	@./run.sh

clean_target:
	@rm -rf target/
