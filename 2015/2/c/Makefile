FLAGS := "-std=c23 -O3"

all:
	mkdir -p build
	$(CC) main.c $(FLAGS) -o build/main

run:all
	build/main

clean:
	rm -rf out
