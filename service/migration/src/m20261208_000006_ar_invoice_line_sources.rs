use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Where a customer invoice line made from a sales order's posted delivery
/// comes from (`POST /v1/sales/orders/{id}/invoice`). The sales order and its
/// line are order's records, the delivery and its line fulfillment's: plain
/// UUIDs with no foreign key, all four set or none (a line entered by hand).
///
/// `delivered_quantity` is the delivery line's quantity when the invoice line
/// was made: the most the line may bill when the draft is edited.
///
/// A delivery line is on at most one invoice that is not void.
/// `active_delivery_line_id` holds it while the invoice counts (a draft
/// included), under a unique index, and is cleared when the invoice is voided.
/// The partial index is also the lookup of which delivery lines are held.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(
            "ALTER TABLE ar_invoice_lines
                ADD COLUMN sales_order_id uuid NULL,
                ADD COLUMN sales_order_line_id uuid NULL,
                ADD COLUMN delivery_id uuid NULL,
                ADD COLUMN delivery_line_id uuid NULL,
                ADD COLUMN active_delivery_line_id uuid NULL,
                ADD COLUMN delivered_quantity numeric(19,2) NULL,
                ADD CONSTRAINT ar_invoice_lines_source_complete CHECK (
                    (sales_order_id IS NULL AND sales_order_line_id IS NULL
                        AND delivery_id IS NULL AND delivery_line_id IS NULL
                        AND active_delivery_line_id IS NULL AND delivered_quantity IS NULL)
                    OR (sales_order_id IS NOT NULL AND sales_order_line_id IS NOT NULL
                        AND delivery_id IS NOT NULL AND delivery_line_id IS NOT NULL
                        AND delivered_quantity IS NOT NULL
                        AND (active_delivery_line_id IS NULL
                            OR active_delivery_line_id = delivery_line_id))
                )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE UNIQUE INDEX idx_ar_invoice_lines_active_delivery_line_id
                ON ar_invoice_lines (tenant_id, active_delivery_line_id)
                WHERE active_delivery_line_id IS NOT NULL",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_ar_invoice_lines_delivery_line_id
                ON ar_invoice_lines (tenant_id, delivery_line_id)
                WHERE delivery_line_id IS NOT NULL",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared("DROP INDEX IF EXISTS idx_ar_invoice_lines_delivery_line_id")
            .await?;
        db.execute_unprepared("DROP INDEX IF EXISTS idx_ar_invoice_lines_active_delivery_line_id")
            .await?;
        db.execute_unprepared(
            "ALTER TABLE ar_invoice_lines
                DROP CONSTRAINT IF EXISTS ar_invoice_lines_source_complete,
                DROP COLUMN IF EXISTS delivered_quantity,
                DROP COLUMN IF EXISTS active_delivery_line_id,
                DROP COLUMN IF EXISTS delivery_line_id,
                DROP COLUMN IF EXISTS delivery_id,
                DROP COLUMN IF EXISTS sales_order_line_id,
                DROP COLUMN IF EXISTS sales_order_id",
        )
        .await?;
        Ok(())
    }
}
