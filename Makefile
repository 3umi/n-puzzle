NAME	= n-puzzle
TARGET	= target/release/$(NAME)
SRCS	= $(shell find src -name '*.rs') Cargo.toml Cargo.lock

all: $(NAME)

$(NAME): $(SRCS)
	cargo build --release
	cp $(TARGET) $(NAME)

clean:
	cargo clean

fclean: clean
	rm -f $(NAME)

re: fclean all

.PHONY: all clean fclean re
