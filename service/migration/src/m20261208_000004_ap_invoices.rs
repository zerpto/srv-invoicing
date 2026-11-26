use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Vendor bills, ported from the monolith's `ap_invoices`. `vendor_id`,
/// `journal_entry_id` and `payable_account_id` are other services' records
/// (partner, accounting): plain UUIDs with no foreign key. `document_id` is
/// this service's `invoice_documents`. A number is unique within a tenant.
///
/// `posting_started_at` and `payable_account_id` lock a draft whose posting
/// has started, as on `ar_invoices`. `down_payment_applied` is what payment
/// applied of the vendor's down payments when the bill was posted; it is
/// already taken off `amount_due`.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(
            "CREATE TABLE ap_invoices (
                created_at timestamptz NOT NULL DEFAULT now(),
                updated_at timestamptz NOT NULL DEFAULT now(),
                id uuid PRIMARY KEY,
                tenant_id uuid NOT NULL,
                vendor_id uuid NOT NULL,
                number varchar NOT NULL,
                vendor_invoice_number varchar NULL,
                status varchar NOT NULL CHECK (status IN ('draft', 'posted', 'partially_paid', 'paid', 'void')),
                invoice_date date NOT NULL,
                due_date date NOT NULL,
                currency varchar NOT NULL,
                notes text NULL,
                subtotal numeric(19,2) NOT NULL,
                tax_total numeric(19,2) NOT NULL,
                total numeric(19,2) NOT NULL,
                amount_due numeric(19,2) NOT NULL,
                apply_down_payments boolean NOT NULL DEFAULT false,
                down_payment_applied numeric(19,2) NOT NULL DEFAULT 0,
                document_id uuid NULL REFERENCES invoice_documents(id) ON UPDATE CASCADE ON DELETE SET NULL,
                journal_entry_id uuid NULL,
                payable_account_id uuid NULL,
                posting_started_at timestamptz NULL
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE UNIQUE INDEX idx_ap_invoices_tenant_number ON ap_invoices (tenant_id, number)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_ap_invoices_tenant_status ON ap_invoices (tenant_id, status)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_ap_invoices_tenant_vendor_id ON ap_invoices (tenant_id, vendor_id)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_ap_invoices_tenant_due_date ON ap_invoices (tenant_id, due_date)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_ap_invoices_tenant_created ON ap_invoices (tenant_id, created_at, id)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_ap_invoices_document_id ON ap_invoices (document_id)",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS ap_invoices")
            .await?;
        Ok(())
    }
}
