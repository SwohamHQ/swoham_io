# swoham_io

Easier CLI input and parsing helpers for Rust.

`swoham_io` provides simple utilities for reading input from standard input and parsing values into common Rust types.

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
swoham_io = "0.1.0"
```

## Usage

```rust
use swoham_io::*;

fn main() {
    let name = input("Enter your name: ");
    let number_int = int(input("Enter a integer number: "));
    let number_long = long(input("Enter a Long number: "));
    let number_float = float(input("Enter a Float number: "));
    let number_double = double(input("Enter a double number: "));

    println!("Hello, {}!", name);
    println!("Integer number: {}", number_int);
    println!("Long number: {}", number_long);
    println!("Float number: {}", number_float);
    println!("Double number: {}", number_double)
}
```

## Features

- Simple command-line input.
- Convenient parsing helpers.
- Standard library only.
- No unnecessary dependencies.

## Requirements

- Rust 2024 edition or compatible toolchain.

## License

Licensed under either of:

- MIT License
- Apache License, Version 2.0

at your option.