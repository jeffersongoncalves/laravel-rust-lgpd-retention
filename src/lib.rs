//! LGPD retention (art. 15 and 16) for Laravel for Rust: once a column's retention period ends,
//! anonymize it with its own strategy (`Keep` columns are nullified: the legal duty to keep them
//! ended too). Runs daily; tombstones make it idempotent and let `lgpd:retention-reapply` erase
//! data a backup restore brought back. The work is the [`laravel_rust_privacy::retention`]
//! engine's, over the retention periods declared on `laravel-rust-lgpd` fields.

use laravel::config::{Config, Env};
use laravel::console::clap;
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel_rust_privacy::retention;

pub use laravel_rust_privacy::{RetentionRow, Tombstone};

/// Anonymize what expired (or only count it, `dry_run`). One row per model column with a
/// retention period.
///
/// # Errors
///
/// When a query fails or there is no hash key.
pub async fn run(dry_run: bool) -> laravel::Result<Vec<RetentionRow>> {
    retention::apply(dry_run).await
}

/// Re-anonymize tombstoned columns that came back. Returns how many.
///
/// # Errors
///
/// When a query fails or there is no hash key.
pub async fn reapply() -> laravel::Result<u64> {
    retention::reapply().await
}

/// `lgpd:retention [--dry-run]`.
#[derive(clap::Parser)]
#[command(
    name = "lgpd:retention",
    about = "Anonymize personal data whose LGPD retention period ended"
)]
pub struct RetentionCommand {
    /// Only count the records that would be anonymized.
    #[arg(long)]
    dry_run: bool,
}

#[laravel::console::command]
impl RetentionCommand {
    async fn handle(self) -> laravel::Result<()> {
        let report = run(self.dry_run).await?;
        if report.is_empty() {
            println!("No personal data with a retention period declared.");
        }
        let verb = if self.dry_run {
            "would anonymize"
        } else {
            "anonymized"
        };
        for row in report {
            println!(
                "{}.{} ({}): {verb} {}",
                row.model, row.column, row.retention, row.records
            );
        }
        Ok(())
    }
}

/// `lgpd:retention-reapply`.
#[derive(clap::Parser)]
#[command(
    name = "lgpd:retention-reapply",
    about = "Re-anonymize tombstoned columns that came back (backup restore)"
)]
pub struct ReapplyCommand;

#[laravel::console::command]
impl ReapplyCommand {
    async fn handle(self) -> laravel::Result<()> {
        println!("{} column(s) re-anonymized.", reapply().await?);
        Ok(())
    }
}

/// Registers both commands and runs the retention daily.
pub struct LgpdRetentionServiceProvider;

impl ServiceProvider for LgpdRetentionServiceProvider {
    fn config(&self, _config: &mut Config, _env: &Env) {}

    fn register(&self, app: &mut Registrar) {
        app.commands().add::<RetentionCommand>();
        app.commands().add::<ReapplyCommand>();
        app.schedule()
            .call(async || {
                run(false).await?;
                Ok(())
            })
            .name("lgpd:retention")
            .daily();
    }
}
