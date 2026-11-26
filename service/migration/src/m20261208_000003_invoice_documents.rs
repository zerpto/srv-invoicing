use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Uploaded vendor invoice files, ported from the monolith's
/// `invoice_documents`. Invoicing owns them; a bill points to one with
/// `document_id`. The upload endpoints are not built yet, so nothing writes
/// here, but a bill's `document_id` is checked against this table.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(
            "CREATE TABLE invoice_documents (
                created_at timestamptz NOT NULL DEFAULT now(),
                updated_at timestamptz NOT NULL DEFAULT now(),
                id uuid PRIMARY KEY,
                tenant_id uuid NOT NULL,
                filename varchar NOT NULL,
                content_type varchar NOT NULL,
                size bigint NOT NULL,
                storage_path varchar NOT NULL
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_invoice_documents_tenant ON invoice_documents (tenant_id, id)",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS invoice_documents")
            .await?;
        Ok(())
    }
}
