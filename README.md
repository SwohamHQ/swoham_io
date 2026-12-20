# swoham_io

[![Crates.io](https://img.shields.io/crates/v/swoham_io.svg)](https://crates.io/crates/swoham_io)
[![License](https://img.shields.io/crates/l/swoham_io.svg)](https://github.com/SwohamHQ/swoham_io)

Simple CLI input and parsing helpers for Rust.

`swoham_io` provides convenient utilities for reading input from standard input and parsing values into common Rust types.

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
    let number_int = int(input("Enter an integer: "));
    let number_long = long(input("Enter a long integer: "));
    let number_float = float(input("Enter a float: "));
    let number_double = double(input("Enter a double: "));

    println!("Hello, {}!", name);
    println!("Integer: {}", number_int);
    println!("Long: {}", number_long);
    println!("Float: {}", number_float);
    println!("Double: {}", number_double);
}
```

## Features

- Simple command-line input.
- Convenient parsing helpers.
- Standard library only.
- No external dependencies.

## Requirements

- Rust 2024 edition or a compatible toolchain.

## License

Licensed under either of:

- MIT License
- Apache License, Version 2.0

at your option.
