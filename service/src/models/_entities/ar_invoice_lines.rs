//! `SeaORM` entity for the `ar_invoice_lines` table.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "ar_invoice_lines")]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub ar_invoice_id: Uuid,
    pub position: i64,
    pub item_id: Option<Uuid>,
    pub account_id: Uuid,
    pub description: String,
    #[sea_orm(column_type = "Decimal(Some((19, 2)))")]
    pub quantity: Decimal,
    #[sea_orm(column_type = "Decimal(Some((19, 2)))")]
    pub unit_price: Decimal,
    #[sea_orm(column_type = "Decimal(Some((19, 2)))")]
    pub line_subtotal: Decimal,
    #[sea_orm(column_type = "Decimal(Some((19, 2)))")]
    pub line_tax: Decimal,
    #[sea_orm(column_type = "Decimal(Some((19, 2)))")]
    pub line_total: Decimal,
    /// The source of a line made from a posted delivery (order's and
    /// fulfillment's records); all `None` on a line entered by hand.
    pub sales_order_id: Option<Uuid>,
    pub sales_order_line_id: Option<Uuid>,
    pub delivery_id: Option<Uuid>,
    pub delivery_line_id: Option<Uuid>,
    /// `delivery_line_id` while the invoice is not void: the claim on the
    /// delivery line (unique per tenant).
    pub active_delivery_line_id: Option<Uuid>,
    /// The delivery line's quantity when the line was made.
    #[sea_orm(column_type = "Decimal(Some((19, 2)))", nullable)]
    pub delivered_quantity: Option<Decimal>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}
