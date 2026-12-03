# Laravel Pay Pocket for Rust

[![Tests](https://github.com/toneflix/laravel-pay-pocket-rs/actions/workflows/tests.yml/badge.svg)](https://github.com/toneflix/laravel-pay-pocket-rs/actions/workflows/tests.yml)

A multi-wallet package for [Laravel Rust](https://crates.io/crates/laravel-rust) with transaction logging and payments. It's the Rust port of the PHP package [`toneflix/laravel-pay-pocket`](https://github.com/toneflix/laravel-pay-pocket), and it keeps that package's tables, wallet priority and operations.

This package doesn't take payments from payment platforms. It manages virtual money: deposits into wallets, and payments out of them.

## Installation

Add the crate, with the feature for your database driver (`postgres`, `mysql` or `sqlite`):

```shell
cargo add laravel-pay-pocket --features postgres
```

Register the service provider in `src/app.rs`:

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(pay_pocket::PayPocketServiceProvider);
    })
```

Then run the migrations. The provider registers the `wallets` and `wallets_logs` tables with your application's migrations:

```shell
laravel migrate
```

## Configuration

| Variable | Default | Meaning |
| --- | --- | --- |
| `PAY_POCKET_WALLETS` | `wallet_main,wallet_escrow` | The wallet types, highest payment priority first |
| `PAY_POCKET_REFERENCE_PREFIX` | empty | The prefix of every log reference |
| `PAY_POCKET_REFERENCE_LENGTH` | `12` | The length of the random part of a log reference |

You can also change the settings in code, including a generator for references:

```rust
.with_config(|config, _| {
    let pocket = config.section_mut::<pay_pocket::PayPocketConfig>();

    pocket.wallets = vec!["wallet_main".into(), "wallet_bonus".into()];
    pocket.reference_generator = Some(|| laravel::str::uuid().to_string());
})
```

### Wallet priority

The order of `PAY_POCKET_WALLETS` decides which wallet pays first. With `wallet_main` holding 10 and `wallet_escrow` holding 20, a payment of 15 takes all 10 from `wallet_main` and the other 5 from `wallet_escrow`.

## Usage

Every model with an `i64` key owns wallets. Import `ManagesWallet` to use the operations on it:

```rust
use pay_pocket::ManagesWallet;

let amount: Decimal = "123.45".parse()?;

// Deposit into a wallet, with optional notes for the log.
user.deposit("wallet_main", &amount, Some("You sold pizza.")).await?;

// Pay from any wallet, in priority order. Returns a log for each wallet it charged.
let logs = user.pay(&"100".parse()?, &[], Some("Order #12")).await?;

// Pay only from the wallets you name.
user.pay(&"20".parse()?, &["wallet_escrow"], None).await?;

// Balances.
let total = user.wallet_balance().await?;
let main = user.wallet_balance_by_type("wallet_main").await?;
let enough = user.has_sufficient_balance(&"50".parse()?).await?;
```

The same operations are on the `PayPocket` service, the counterpart of the PHP facade. Resolve it with `pay_pocket::pay_pocket()` or inject it with `Inject<PayPocket>`:

```rust
let pocket = pay_pocket::pay_pocket().await?;

pocket.deposit(&user, "wallet_main", &amount, None).await?;
let total = pocket.check_balance(&user).await?;
let logs = pocket.logs(&wallet, 25).await?; // One page, newest first.
```

An owner that isn't a model can use `Owner::new("team", 7)`.

### Errors

Each operation returns a `laravel::Result`. A failed check is a `pay_pocket::Error`, which you can find with `error.downcast_ref::<pay_pocket::Error>()`. Returned from a handler, it responds with the status in brackets:

| Variant | PHP exception | When |
| --- | --- | --- |
| `InsufficientBalance` (402) | `InsufficientBalanceException` | The wallets can't cover a payment |
| `InvalidValue` (422) | `InvalidValueException` | A deposit of zero or less |
| `InvalidWalletType` (422) | `InvalidWalletTypeException` | A wallet type that isn't configured |
| `InvalidDeposit` (422) | `InvalidDepositException` | Kept for parity, not returned today |
| `WalletNotFound` (404) | `WalletNotFoundException` | The owner has no wallet of that type yet |

### Events

Every balance change dispatches `pay_pocket::TransactionCompleted`, with the direction (`inc` or `dec`), the value, the wallet and its log. Its listeners wait until the transaction commits, and a failed payment dispatches nothing.

### Transactions

Each deposit and payment runs in a database transaction and locks the wallet rows it changes, so a payment that its wallets can't cover changes nothing. Called inside your own `db::transaction`, an operation joins it as a savepoint.

### Client IP

The provider adds a global middleware that records each request's client IP, which the logs store in `ip`. Outside a request, such as in a queued job, `ip` is empty unless you run the work in `pay_pocket::with_client_ip(ip, async { .. })`.

## Differences from the PHP package

- Wallet types come from configuration (`PAY_POCKET_WALLETS`) instead of a published `WalletEnums` enum. Their order is still the payment priority.
- Payments follow that priority order. The PHP package documents it but reads the wallets in table order.
- `owner_type` and `loggable_type` store morph names (`user`, `wallet`) instead of PHP class names. Owners need an `i64` key.
- Balances and amounts are exact `Decimal` values, not floats, and the sufficiency check compares them exactly. The PHP package compares whole numbers.
- `wallets` has a unique index on the owner and the type, so concurrent first deposits can't create two wallets of the same type.
- `wallets_logs.ip` is nullable, since there's no request outside HTTP handlers. The `notes` and `reference` columns are part of the first migration instead of a later one.
- References come from a prefix plus a random string or a generator function, instead of a configured class and static method.
- The empty `laravel-pay-pocket` console command and the package views aren't ported.

## Testing

```shell
cargo test
```

The tests use an in-memory SQLite database. Set `TEST_DATABASE_URL` and the matching feature to run them on another database:

```shell
TEST_DATABASE_URL=postgres://postgres@127.0.0.1/pay_pocket cargo test --features postgres
```

## License

The MIT License (MIT). See [LICENSE.md](LICENSE.md).
