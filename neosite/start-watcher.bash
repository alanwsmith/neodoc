#!/bin/bash



# cargo watch -c -w "." -w "../website" -x 'test test_function_runner -- --color=always --nocapture'

# cargo watch -c -x 'test --color=always -- --color=always --nocapture'


#cargo watch -c -x "test -- --nocapture && cargo clippy"

# cargo watch -q -c -x 'test solo -- --nocapture --quiet && cargo test -- --nocapture --quiet && cargo clippy --quiet && cargo run --quiet'


# cargo watch -c -x 'test --color=always -- --color=always --nocapture'

cargo watch -c -x run
