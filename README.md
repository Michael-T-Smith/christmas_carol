# A Christmas Carol in Rust 🎄

A beginner's learning project implementing "The Twelve Days of Christmas" song in Rust, demonstrating fundamental language concepts through interactive CLI input handling.

## Overview

This project is part of my self-directed journey learning Rust fundamentals by following the official [Rust Programming Language documentation](https://doc.rust-lang.org). The application allows users to enter a digit (1-102) to retrieve individual lyrical lines from "The Twelve Days of Christmas" carol.

## Learning Objectives Achieved

Through building this project, I practiced and mastered:

- **Data Structures**: Working with fixed-size arrays (`const [&str; 102]`)
- **Type System**: Understanding `usize`, `String`, and `&str` types
- **Control Flow**: `loop`, `if` conditionals, and `continue` statements
- **Error Handling**: Pattern matching with `match` and `Result` types
- **Input/Output**: Reading user input via `std::io` and displaying output
- **Functions**: Defining functions with parameters and return types
- **String Operations**: `trim()`, `parse()`, and string borrowing
- **Common Pitfalls**: State management in loops (clearing input buffers)

## Technical Details

| Feature | Implementation |
|---------|-----------------|
| **Data Storage** | Constant array of 102 string slices covering all 12 days |
| **Input Validation** | Range checking (1-102) with user-friendly error messages |
| **Error Handling** | `match` expression for parsing `Result` types |
| **Function Design** | Single `get_lyric()` function using array indexing |
| **User Loop** | Infinite loop with input validation and buffer management |

## Key Code Concepts

### Result Type Handling
let guess: usize = match input.trim().parse() {
    Ok(num) => num,
    Err(_) => 0,
};

This demonstrates pattern matching on Result<T, E> to safely parse user input.
Input Buffer Management
rust

input.clear();  // Critical: prevents input accumulation in loop
io::stdin().read\_line(&mut input).expect("Invalid input!");

Learning that read_line() appends to the string buffer, requiring explicit clearing.
Array Access with Bounds
rust

fn get\_lyric(num: usize) -> &'static str {
    ARR[num - 1]  // Convert 1-indexed user input to 0-indexed array
}

How to Run
bash

cargo new christmas\_carol
cd christmas\_carol
# Replace src/main.rs with this code
cargo run

Then enter a number between 1 and 102 to retrieve a lyric.
Lessons Learned

    State Clearing: Always manage mutable state explicitly in loops
    Type Safety: Rust's type system prevents common parsing errors
    Error Handling: Pattern matching is more explicit and safer than exceptions
    String Types: Understanding String vs &str and when to use each
    Ownership: How borrowing works with read_line(&mut input)

Next Steps

Potential improvements to deepen learning:

    Refactor the large array into a more maintainable structure
    Add command-line arguments using std::env
    Implement a more sophisticated error type instead of defaulting to 0
    Add unit tests using Rust's testing framework
    Practice lifetimes with string references

Resources Used

    The Rust Programming Language (Official Book)
    Rust standard library documentation for std::io and string operations

Purpose

This project serves as a foundation for my progression toward smart contract security auditing. Understanding Rust fundamentals is essential for auditing smart contracts on platforms like Code4rena, Immunify, and Sherlock, where secure code patterns and error handling are critical for identifying vulnerabilities.
