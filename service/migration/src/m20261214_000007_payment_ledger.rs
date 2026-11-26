use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// What this service has learnt from payment's events. Payment owns the
/// payments and allocations; the ids here are its plain UUIDs, with no foreign
/// key.
///
/// `payment_allocations` has one row per allocation (`id` is payment's
/// `allocation_id`), written by whichever event about it arrives first. Its
/// flags only ever go from false to true, so redelivered and reordered events
/// end in the same row: `applied` (an event that applied it arrived),
/// `down_payment` (it is one the bill's `down_payment_applied` already counts)
/// and `removed` (taken back or voided). A document's amount due is worked out
/// from these rows, never added to or subtracted from in place.
///
/// `customer_prepayments` has one row per customer payment with money no
/// invoice took (`id` is payment's `payment_id`).
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(
            "CREATE TABLE payment_allocations (
                created_at timestamptz NOT NULL DEFAULT now(),
                updated_at timestamptz NOT NULL DEFAULT now(),
                id uuid PRIMARY KEY,
                tenant_id uuid NOT NULL,
                document_kind varchar NOT NULL CHECK (document_kind IN ('ar_invoice', 'ap_invoice')),
                document_id uuid NOT NULL,
                payment_id uuid NOT NULL,
                amount numeric(19,2) NOT NULL CHECK (amount > 0),
                applied boolean NOT NULL DEFAULT false,
                down_payment boolean NOT NULL DEFAULT false,
                removed boolean NOT NULL DEFAULT false
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_payment_allocations_document ON payment_allocations (tenant_id, document_id)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE TABLE customer_prepayments (
                created_at timestamptz NOT NULL DEFAULT now(),
                updated_at timestamptz NOT NULL DEFAULT now(),
                id uuid PRIMARY KEY,
                tenant_id uuid NOT NULL,
                customer_id uuid NOT NULL,
                amount numeric(19,2) NOT NULL CHECK (amount > 0)
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_customer_prepayments_customer ON customer_prepayments (tenant_id, customer_id)",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared("DROP TABLE IF EXISTS customer_prepayments")
            .await?;
        db.execute_unprepared("DROP TABLE IF EXISTS payment_allocations")
            .await?;
        Ok(())
    }
}
