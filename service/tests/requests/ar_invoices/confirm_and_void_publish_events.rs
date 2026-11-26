use loco_rs::testing::prelude::*;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_core::events::outbox;
use zerpto_invoicing::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{act::act, invoice_order::invoice_order};

/// The payloads recorded on `subject` for the invoice `invoice_id` (plain
/// UUID).
async fn recorded(db: &sea_orm::DatabaseConnection, subject: &str, invoice_id: &str) -> Vec<Value> {
    outbox::Entity::find()
        .filter(outbox::Column::Subject.eq(subject))
        .order_by_asc(outbox::Column::CreatedAt)
        .all(db)
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.payload)
        .filter(|payload| payload["data"]["invoice_id"] == invoice_id)
        .collect()
}

#[tokio::test]
#[serial]
async fn confirm_and_void_publish_events() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let body = json!({"invoice_date": "2026-10-18", "delivery_ids": [Fixture::Delivery.id()]});
        let (status, resp) = invoice_order(&request, &token, Fixture::SalesOrder, body).await;
        assert_eq!(status, 201, "{resp}");
        let inv = resp["data"].clone();
        let uuid = inv["id"].as_str().unwrap().trim_start_matches("inv-").to_string();
        let path = format!("/v1/ar/invoices/{}", inv["id"].as_str().unwrap());

        // A manual line besides the sourced ones.
        let mut lines: Vec<Value> = inv["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| json!({"id": l["id"], "item_id": l["item_id"], "description": l["description"], "quantity": l["quantity"], "unit_price": l["unit_price"], "account_id": l["account_id"]}))
            .collect();
        lines.push(json!({"description": "Jasa pasang", "quantity": "1", "unit_price": "50000", "account_id": Fixture::RevenueAccount.id()}));
        let (status, resp) = call(&request, "PATCH", &path, &token, Some(json!({"lines": lines})), None).await;
        assert_eq!(status, 200, "{resp}");
        let inv = resp["data"].clone();

        // Nothing is published for a draft.
        let posted_subject = "zerpto.invoicing.ar_invoice.posted";
        let voided_subject = "zerpto.invoicing.ar_invoice.voided";
        assert!(recorded(&ctx.db, posted_subject, &uuid).await.is_empty());

        let (status, resp) = act(&request, &token, &inv, "confirm").await;
        assert_eq!(status, 200, "{resp}");
        let entry = resp["data"]["journal_entry_id"].as_str().unwrap().trim_start_matches("jen-").to_string();
        let posted = recorded(&ctx.db, posted_subject, &uuid).await;
        assert_eq!(posted.len(), 1);
        let event = &posted[0];
        assert_eq!(event["type"], "ar_invoice.posted");
        assert_eq!(event["tenant_id"], tenant.to_string());
        let data = &event["data"];
        assert_eq!(data["tenant_id"], tenant.to_string());
        assert_eq!(data["number"], inv["number"]);
        assert_eq!(data["customer_id"], Fixture::Customer.wire());
        assert_eq!(data["invoice_date"], "2026-10-18");
        assert_eq!(data["due_date"], "2026-11-17");
        assert_eq!(data["currency"], "IDR");
        assert_eq!(data["total"], "2800000.00");
        assert_eq!(data["journal_entry_id"], entry);
        assert_eq!(data["sales_order_ids"], json!([Fixture::SalesOrder.wire()]));
        let lines = data["lines"].as_array().unwrap();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0]["line_id"], inv["lines"][0]["id"].as_str().unwrap().trim_start_matches("invl-"));
        assert_eq!(lines[0]["item_id"], Fixture::Item.wire());
        assert_eq!(lines[0]["quantity"], "40.00");
        assert_eq!(lines[0]["amount"], "2600000.00");
        assert_eq!(lines[0]["sales_order_id"], Fixture::SalesOrder.wire());
        assert_eq!(lines[0]["sales_order_line_id"], Fixture::SalesOrderLine.wire());
        assert_eq!(lines[0]["delivery_id"], Fixture::Delivery.wire());
        assert_eq!(lines[0]["delivery_line_id"], Fixture::DeliveryLine.wire());
        assert_eq!(lines[1]["item_id"], Value::Null);
        assert_eq!(lines[1]["delivery_line_id"], Fixture::DeliveryServiceLine.wire());
        for field in ["item_id", "sales_order_id", "sales_order_line_id", "delivery_id", "delivery_line_id"] {
            assert_eq!(lines[2][field], Value::Null, "{field}");
        }
        assert_eq!(lines[2]["amount"], "50000.00");

        // A repeated confirm publishes nothing more.
        assert_eq!(act(&request, &token, &inv, "confirm").await.0, 409);
        assert_eq!(recorded(&ctx.db, posted_subject, &uuid).await.len(), 1);

        let (status, resp) = act(&request, &token, &inv, "void").await;
        assert_eq!(status, 200, "{resp}");
        let voided = recorded(&ctx.db, voided_subject, &uuid).await;
        assert_eq!(voided.len(), 1);
        let event = &voided[0];
        assert_eq!(event["type"], "ar_invoice.voided");
        let today = chrono::Utc::now().with_timezone(&chrono_tz::Asia::Jakarta).date_naive();
        assert_eq!(event["data"]["voided_on"], today.to_string());
        assert_eq!(event["data"]["journal_entry_id"], entry);
        assert_eq!(event["data"]["total"], "2800000.00");
        assert_eq!(event["data"]["lines"], posted[0]["data"]["lines"]);
        assert_eq!(event["data"]["sales_order_ids"], json!([Fixture::SalesOrder.wire()]));

        // A repeated void publishes nothing more, and nothing else was
        // published for this invoice.
        assert_eq!(act(&request, &token, &inv, "void").await.0, 409);
        assert_eq!(recorded(&ctx.db, voided_subject, &uuid).await.len(), 1);
        assert_eq!(recorded(&ctx.db, posted_subject, &uuid).await.len(), 1);
    })
    .await;
}
