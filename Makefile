# Compiler
CC = gcc

# Sources and output
SRC = wordle.c
BIN = wordle

# Flags
CFLAGS_DEBUG   = -g -O0
CFLAGS_RELEASE = -O3 -march=native -flto
LDFLAGS_RELEASE = -s

# Default target
all: debug

debug: $(SRC)
	$(CC) $(CFLAGS_DEBUG) -o $(BIN)-debug $(SRC)

release: $(SRC)
	$(CC) $(CFLAGS_RELEASE) $(LDFLAGS_RELEASE) -o $(BIN) $(SRC)

clean:
	rm -f $(BIN) $(BIN)-debug

.PHONY: all debug release clean
