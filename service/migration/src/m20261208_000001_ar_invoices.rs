use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Customer invoices, ported from the monolith's `ar_invoices`. `customer_id`,
/// `journal_entry_id` and `receivable_account_id` are other services' records
/// (partner, accounting): plain UUIDs with no foreign key. A number is unique
/// within a tenant.
///
/// `posting_started_at` and `receivable_account_id` are this service's own: a
/// draft whose posting has started is locked (its journal entry may already
/// be booked in accounting), and a retry of the post sends the same entry,
/// to the account frozen here.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(
            "CREATE TABLE ar_invoices (
                created_at timestamptz NOT NULL DEFAULT now(),
                updated_at timestamptz NOT NULL DEFAULT now(),
                id uuid PRIMARY KEY,
                tenant_id uuid NOT NULL,
                customer_id uuid NOT NULL,
                number varchar NOT NULL,
                status varchar NOT NULL CHECK (status IN ('draft', 'posted', 'partially_paid', 'paid', 'void')),
                invoice_date date NOT NULL,
                due_date date NOT NULL,
                currency varchar NOT NULL,
                notes text NULL,
                subtotal numeric(19,2) NOT NULL,
                tax_total numeric(19,2) NOT NULL,
                total numeric(19,2) NOT NULL,
                amount_due numeric(19,2) NOT NULL,
                journal_entry_id uuid NULL,
                receivable_account_id uuid NULL,
                posting_started_at timestamptz NULL
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE UNIQUE INDEX idx_ar_invoices_tenant_number ON ar_invoices (tenant_id, number)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_ar_invoices_tenant_status ON ar_invoices (tenant_id, status)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_ar_invoices_tenant_customer_id ON ar_invoices (tenant_id, customer_id)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_ar_invoices_tenant_due_date ON ar_invoices (tenant_id, due_date)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_ar_invoices_tenant_created ON ar_invoices (tenant_id, created_at, id)",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS ar_invoices")
            .await?;
        Ok(())
    }
}
