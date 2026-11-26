use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Customer invoice lines. `item_id` and `account_id` are other services'
/// records (inventory, accounting): plain UUIDs with no foreign key.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(
            "CREATE TABLE ar_invoice_lines (
                created_at timestamptz NOT NULL DEFAULT now(),
                updated_at timestamptz NOT NULL DEFAULT now(),
                id uuid PRIMARY KEY,
                tenant_id uuid NOT NULL,
                ar_invoice_id uuid NOT NULL REFERENCES ar_invoices(id) ON UPDATE CASCADE ON DELETE CASCADE,
                position bigint NOT NULL,
                item_id uuid NULL,
                account_id uuid NOT NULL,
                description varchar NOT NULL,
                quantity numeric(19,2) NOT NULL,
                unit_price numeric(19,2) NOT NULL,
                line_subtotal numeric(19,2) NOT NULL,
                line_tax numeric(19,2) NOT NULL,
                line_total numeric(19,2) NOT NULL
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_ar_invoice_lines_invoice ON ar_invoice_lines (ar_invoice_id, position)",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS ar_invoice_lines")
            .await?;
        Ok(())
    }
}
