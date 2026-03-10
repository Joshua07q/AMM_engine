# AMM Engine

## Overview

The AMM Engine is a rudimentary implementation of an Automated Market Maker (AMM) designed in Rust. It provides a basic simulation of a token swap mechanism, typical of decentralized exchanges that utilize AMM for trading cryptocurrencies. The project contains models for a liquidity pool and a wallet, enabling swaps between two tokens.

## Project Structure

- **Cargo.toml**: Contains the project metadata and dependencies.
- **Cargo.lock**: Manages the exact versions of dependencies used in the project.
- **src/main.rs**: The main Rust file where the logic for the AMM, including the pool and wallet management, is implemented.

## Features

- **Liquidity Pool**: Facilitates token swaps. Users can swap between `TokenOne` and `TokenTwo`.
- **Wallet**: Manages token balances, allowing deposits and withdrawals.
- **Swapping Functionality**: Allows swapping of `TokenOne` for `TokenTwo` and vice versa through a simple command line interface.

## Prerequisites

- Ensure you have [Rust](https://www.rust-lang.org/tools/install) installed on your machine.

## Setup Instructions

1. Clone the repository:
    ```sh
    git clone https://github.com/Joshua07q/AMM_engine.git
    cd AMM_engine
    ```

2. Build the project:
    ```sh
    cargo build
    ```

3. Run the project:
    ```sh
    cargo run
    ```

## Usage

Upon running the application, users are prompted to enter values of `TokenOne` and `TokenTwo` for swapping. Initial balances of both tokens are deposited into the wallet, and swaps are executed based on user input.

## Contribution

Contributions are welcome! Please fork the repository and submit a pull request for any improvements or additional features you would like to see.

## License

This project is licensed under the MIT License.
