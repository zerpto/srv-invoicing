use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Vendor bill lines. `item_id` and `account_id` are other services' records
/// (inventory, accounting), and so are the goods receipt and purchase order a
/// line bills (fulfillment, order): plain UUIDs with no foreign key.
///
/// A line for a receipt keeps a snapshot of the three-way match, taken when
/// the line is written: the receipt and order it belongs to, the quantity
/// received and the price ordered. Reads and the match on posting use it and
/// ask no other service.
///
/// A receipt line is on one bill that is not void: `active_receipt_line_id`
/// holds it while the bill counts, under a unique index, and is cleared when
/// the bill is voided.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(
            "CREATE TABLE ap_invoice_lines (
                created_at timestamptz NOT NULL DEFAULT now(),
                updated_at timestamptz NOT NULL DEFAULT now(),
                id uuid PRIMARY KEY,
                tenant_id uuid NOT NULL,
                ap_invoice_id uuid NOT NULL REFERENCES ap_invoices(id) ON UPDATE CASCADE ON DELETE CASCADE,
                position bigint NOT NULL,
                item_id uuid NULL,
                account_id uuid NOT NULL,
                description varchar NOT NULL,
                quantity numeric(19,2) NOT NULL,
                unit_price numeric(19,2) NOT NULL,
                line_subtotal numeric(19,2) NOT NULL,
                line_tax numeric(19,2) NOT NULL,
                line_total numeric(19,2) NOT NULL,
                receipt_line_id uuid NULL,
                active_receipt_line_id uuid NULL,
                goods_receipt_id uuid NULL,
                purchase_order_id uuid NULL,
                purchase_order_line_id uuid NULL,
                received_quantity numeric(19,2) NULL,
                ordered_unit_price numeric(19,2) NULL
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_ap_invoice_lines_invoice ON ap_invoice_lines (ap_invoice_id, position)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE UNIQUE INDEX idx_ap_invoice_lines_active_receipt_line_id ON ap_invoice_lines (active_receipt_line_id)",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS ap_invoice_lines")
            .await?;
        Ok(())
    }
}
