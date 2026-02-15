# Blockchain (Rust)

A small, interactive command-line blockchain toy project written in Rust. It is intended for learning and experimentation, not production use.

## Features
- Interactive CLI for creating transactions and mining blocks
- Proof-of-work loop with adjustable difficulty
- Adjustable block reward
- Simple Merkle root calculation over pending transactions

## How It Works
- A `Chain` keeps an in-memory list of `Block`s.
- A `Block` has a `Blockheader` with timestamp, nonce, previous hash, Merkle root, and difficulty.
- Transactions are collected in a pending list, then committed into a new block during mining.
- The Merkle root is built by hashing each transaction (as JSON), pairing hashes, concatenating, and hashing again until one remains. If the number of hashes is odd, the last hash is duplicated.
- Proof-of-work repeatedly hashes the block header until the hash prefix (length = difficulty) is all zeros. This is implemented by parsing the prefix as a decimal number and requiring it to be `0`, which effectively means the prefix must be all `0` characters.

## Requirements
- Rust toolchain (stable)

## Build
```bash
cargo build
```

## Run
```bash
cargo run
```

You will be prompted for:
- Miner address
- Mining difficulty (integer)

Then use the menu to:
- Create a transaction
- Mine a block
- Change difficulty
- Change reward
- Exit

## Example Session (Abbreviated)
```text
Enter miner address: Alice
Enter difficulty: 3

generating blockchain...
MENU:
1. Create new transaction
2. Mine block
3. Change difficulty
4. Change Reward
0. Exit
```

## Project Layout
- `src/main.rs`
- CLI entry point and menu handling
- `src/blockchain.rs`
- Core blockchain data structures and logic
- `Cargo.toml`
- Crate metadata and dependencies

## Notes and Limitations
- No networking or peer-to-peer sync.
- No persistence; chain is stored in memory only.
- No signature verification or account balances.
- Transactions use `f32` for amounts (precision is not guaranteed).
- Difficulty can be set high enough to make mining very slow.

## Troubleshooting
- If mining appears to hang, lower the difficulty.
- If you enter invalid input (non-numeric difficulty or amounts), the program will terminate due to parsing errors.

## License
No license is currently specified.
