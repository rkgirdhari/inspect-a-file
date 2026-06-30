use sqlx::sqlite::SqlitePool;

pub const MIGRATION_SQL: &str = include_str!("../migrations/001_initial.sql");

pub async fn run_migrations(pool: &SqlitePool) -> anyhow::Result<()> {
    tracing::info!("Running database migrations...");
    sqlx::query(MIGRATION_SQL).execute(pool).await?;
    tracing::info!("Migrations complete");
    Ok(())
}
