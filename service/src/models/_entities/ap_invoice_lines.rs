//! `SeaORM` entity for the `ap_invoice_lines` table.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "ap_invoice_lines")]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub ap_invoice_id: Uuid,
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
    pub receipt_line_id: Option<Uuid>,
    #[sea_orm(unique)]
    pub active_receipt_line_id: Option<Uuid>,
    pub goods_receipt_id: Option<Uuid>,
    pub purchase_order_id: Option<Uuid>,
    pub purchase_order_line_id: Option<Uuid>,
    #[sea_orm(column_type = "Decimal(Some((19, 2)))", nullable)]
    pub received_quantity: Option<Decimal>,
    #[sea_orm(column_type = "Decimal(Some((19, 2)))", nullable)]
    pub ordered_unit_price: Option<Decimal>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}
