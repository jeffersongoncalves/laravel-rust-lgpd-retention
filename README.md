![Laravel Rust LGPD Retention](banners/laravel-rust-lgpd-retention.png)

# Laravel Rust LGPD Retention

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-lgpd-retention?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-lgpd-retention/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-lgpd-retention/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-lgpd-retention/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-lgpd-retention?style=flat-square)](LICENSE.md)

LGPD retention (art. 15 and 16) for [Laravel for Rust](https://laravel.com/rust). Personal data must be eliminated once processing ends: this crate reads the retention period declared on each [laravel-rust-lgpd](https://github.com/jeffersongoncalves/laravel-rust-lgpd) field and, once it ends, anonymizes that column with the column's own strategy.

- **Per column:** `name` can expire after 1 year while `email` lasts 2.
- **`Keep` columns are nullified when their retention ends.** `Keep` only protects a column from erasure the subject asks for while a legal duty to store it lasts; that duty ends with the retention period.
- **Tombstones:** which column of which record was anonymized, without any personal data. Nothing is anonymized twice, and after a backup restore `lgpd:retention-reapply` erases the data that came back.

The work runs on the [laravel-rust-privacy](https://github.com/jeffersongoncalves/laravel-rust-privacy) engine.

Rust port of [jeffersongoncalves/laravel-lgpd-retention](https://github.com/jeffersongoncalves/laravel-lgpd-retention).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.
>
> This crate gives you tooling. It does not make you compliant on its own. Retention periods need legal review.

## Installation

```toml
[dependencies]
laravel-rust-lgpd = { git = "https://github.com/jeffersongoncalves/laravel-rust-lgpd" }
laravel-rust-lgpd-retention = { git = "https://github.com/jeffersongoncalves/laravel-rust-lgpd-retention" }
```

```rust
use laravel::time::ToSpan;
use laravel_rust_lgpd::{Field, LgpdServiceProvider, ModelSpec, Strategy};
use laravel_rust_lgpd_retention::LgpdRetentionServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(LgpdServiceProvider::new().model(
            ModelSpec::new("Customer", "customers")
                .field(Field::new("name").anonymize(Strategy::Mask).retention(1.year()))
                .field(Field::new("email").anonymize(Strategy::Hash).retention(2.years()))
                .field(Field::new("tax_id").anonymize(Strategy::Keep).retention(5.years())), // nullified after 5 years
        ));
        providers.add(LgpdRetentionServiceProvider); // daily run + commands
    })
```

The period counts from the model's retention start column (`created_at` by default, change it with `ModelSpec::retention_start(column)`). Tombstones live in the engine's tables, added by its migrations.

## Usage

The provider schedules the retention daily. By hand:

```bash
your-app lgpd:retention --dry-run      # count what would be anonymized
your-app lgpd:retention
your-app lgpd:retention-reapply        # after restoring a backup
```

From code:

```rust
use laravel_rust_lgpd_retention::{reapply, run};

for row in run(false).await? {
    println!("{}.{} ({}): {}", row.model, row.column, row.retention, row.records);
}
reapply().await?; // columns re-anonymized
```

Both return `laravel::Result`: a failed query or a missing hash key (`LGPD_HASH_KEY` / `APP_KEY`) is an error, not a silent zero.

## Testing

```bash
cargo test
```

On Windows, run the database tests in Docker (`rust:1`); SQLite paths on `D:\` trip the test database.

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
