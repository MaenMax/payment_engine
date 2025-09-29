# Payment Engine

A Rust implementation of a simple payment processing engine that handles deposits, withdrawals, disputes, resolutions, and chargebacks.

## Overview

This payment engine processes CSV transaction files and maintains client account balances. It supports the following transaction types:

- **Deposit**: Credits funds to a client account
- **Withdrawal**: Debits funds from a client account (fails if insufficient funds)
- **Dispute**: Holds funds from a previous transaction pending resolution
- **Resolve**: Releases held funds back to available balance
- **Chargeback**: Permanently removes disputed funds and locks the account

## Features

- **Memory Efficient**: Streams CSV data without loading entire files into memory
- **Type Safe**: Uses Rust's type system to prevent common errors
- **Precision**: Handles decimal amounts with 4 decimal places using `rust_decimal`
- **Error Handling**: Comprehensive error handling with graceful failure recovery
- **Testing**: Unit tests and integration tests for all transaction types
- **CLI Interface**: Simple command-line interface as specified

## Usage

```bash
# Build the project
cargo build

# Run with a transaction file
cargo run -- transactions.csv > accounts.csv

# Run tests
cargo test
```

## Input Format

The input CSV should have the following columns:
- `type`: Transaction type (deposit, withdrawal, dispute, resolve, chargeback)
- `client`: Client ID (u16)
- `tx`: Transaction ID (u32)
- `amount`: Decimal amount (optional for dispute/resolve/chargeback)

Example:
```csv
type,client,tx,amount
deposit,1,1,1.0
withdrawal,1,2,0.5
dispute,1,1,
```

## Output Format

The output CSV contains client account information:
- `client`: Client ID
- `available`: Available funds for trading/withdrawal
- `held`: Funds held due to disputes
- `total`: Total funds (available + held)
- `locked`: Whether the account is locked due to chargeback

Example:
```csv
client,available,held,total,locked
1,0.5,0.0,0.5,false
```

## Transaction Logic

### Deposit
- Increases both `available` and `total` funds
- Amount must be positive
- Creates new account if client doesn't exist

### Withdrawal
- Decreases both `available` and `total` funds
- Fails if insufficient available funds
- Fails if account is locked
- Amount must be positive

### Dispute
- Moves funds from `available` to `held`
- `total` remains unchanged
- Fails if transaction doesn't exist or already disputed
- Fails if insufficient available funds

### Resolve
- Moves funds from `held` back to `available`
- `total` remains unchanged
- Fails if transaction not under dispute

### Chargeback
- Removes funds from both `held` and `total`
- Locks the account permanently
- Fails if transaction not under dispute

## Architecture

The engine uses a simple in-memory state management approach:

- **ClientAccount**: Tracks available, held, total funds and lock status
- **ProcessedTransaction**: Tracks transaction state and dispute status
- **PaymentEngine**: Main processing engine with transaction handlers

## Error Handling

The engine handles errors gracefully:
- Invalid transactions are logged and skipped
- Insufficient funds prevent withdrawals
- Invalid dispute operations are ignored
- All errors are logged to stderr

## Testing

The project includes comprehensive tests:

```bash
# Run all tests
cargo test

# Run integration tests
cargo test --test integration_tests

# Run with output
cargo test -- --nocapture
```

Test coverage includes:
- Basic deposit/withdrawal operations
- Dispute/resolve/chargeback flows
- Error conditions and edge cases
- Multiple client scenarios
- Account locking behavior

## Dependencies

- `serde`: Serialization/deserialization
- `csv`: CSV parsing and writing
- `rust_decimal`: High-precision decimal arithmetic
- `rust_decimal_macros`: Decimal literal macros for tests

## Performance Considerations

- **Memory Usage**: O(n) where n is the number of unique clients and transactions
- **Processing**: O(1) per transaction with HashMap lookups
- **Streaming**: Processes CSV line-by-line without loading entire file
- **Precision**: Uses fixed-point arithmetic to avoid floating-point errors

## Safety Features

- **Type Safety**: Rust's type system prevents many common errors
- **Memory Safety**: No null pointer dereferences or buffer overflows
- **Thread Safety**: Single-threaded design avoids concurrency issues
- **Input Validation**: All inputs are validated before processing
- **Error Recovery**: Invalid transactions don't crash the engine

## Example Usage

```bash
# Process sample transactions
cargo run -- sample_transactions.csv

# Expected output:
client,available,held,total,locked
1,1.5,0.0,1.5,false
2,0.0,0.0,0.0,false
3,0.0,0.0,0.0,true
```

## Assumptions

- Client IDs are unique u16 values
- Transaction IDs are unique u32 values
- All amounts have at most 4 decimal places
- Transactions are processed in chronological order
- Invalid transactions are logged and skipped
- Account locking is permanent (no unlock mechanism)
