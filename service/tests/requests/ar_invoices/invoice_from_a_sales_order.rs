use chrono::{Duration, NaiveDate, Utc};
use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::invoice_order::invoice_order;

#[tokio::test]
#[serial]
async fn invoice_from_a_sales_order() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));

        // Every posted delivery line, at the order's prices, for the order's
        // customer and currency; dated today, due in the customer's 30 days.
        let (status, resp) = invoice_order(&request, &token, Fixture::SalesOrder, json!({})).await;
        assert_eq!(status, 201, "{resp}");
        let inv = &resp["data"];
        assert!(inv["id"].as_str().unwrap().starts_with("inv-"));
        assert_eq!(inv["status"], "draft");
        assert_eq!(inv["customer_id"], Fixture::Customer.id());
        assert_eq!(inv["currency"], "IDR");
        assert_eq!(inv["notes"], Value::Null);
        let today = Utc::now()
            .with_timezone(&chrono_tz::Asia::Jakarta)
            .date_naive();
        assert_eq!(inv["invoice_date"], today.to_string());
        assert_eq!(inv["due_date"], (today + Duration::days(30)).to_string());
        assert_eq!(inv["subtotal"], "4050000.00");
        assert_eq!(inv["tax_total"], "0.00");
        assert_eq!(inv["total"], "4050000.00");
        assert_eq!(inv["amount_due"], "4050000.00");

        let lines = inv["lines"].as_array().unwrap();
        assert_eq!(lines.len(), 3);
        let expected = [
            (
                Fixture::DeliveryLine,
                Fixture::Delivery,
                Fixture::SalesOrderLine,
                "40.00",
                "2600000.00",
            ),
            (
                Fixture::DeliveryServiceLine,
                Fixture::Delivery,
                Fixture::SalesOrderServiceLine,
                "1.00",
                "150000.00",
            ),
            (
                Fixture::SecondDeliveryLine,
                Fixture::SecondDelivery,
                Fixture::SalesOrderLine,
                "20.00",
                "1300000.00",
            ),
        ];
        for (line, (delivery_line, delivery, order_line, quantity, subtotal)) in
            lines.iter().zip(expected)
        {
            assert!(line["id"].as_str().unwrap().starts_with("invl-"));
            assert_eq!(line["sales_order_id"], Fixture::SalesOrder.id());
            assert!(line["sales_order_id"].as_str().unwrap().starts_with("so-"));
            assert_eq!(line["sales_order_line_id"], order_line.id());
            assert!(line["sales_order_line_id"]
                .as_str()
                .unwrap()
                .starts_with("sol-"));
            assert_eq!(line["delivery_id"], delivery.id());
            assert!(line["delivery_id"].as_str().unwrap().starts_with("dn-"));
            assert_eq!(line["delivery_line_id"], delivery_line.id());
            assert!(line["delivery_line_id"]
                .as_str()
                .unwrap()
                .starts_with("dnl-"));
            assert_eq!(line["quantity"], quantity);
            assert_eq!(line["line_subtotal"], subtotal);
            assert_eq!(line["line_tax"], "0.00");
            assert_eq!(line["tax_rate_id"], Value::Null);
            assert_eq!(line["account_id"], Fixture::RevenueAccount.id());
        }
        assert_eq!(lines[0]["item_id"], Fixture::Item.id());
        assert_eq!(lines[0]["description"], "Kertas A4 80 gsm (rim)");
        assert_eq!(lines[0]["unit_price"], "65000.00");
        assert_eq!(lines[1]["item_id"], Value::Null);
        assert_eq!(lines[1]["description"], "Ongkos kirim");

        // It reads back as any invoice does.
        let path = format!("/v1/ar/invoices/{}", inv["id"].as_str().unwrap());
        let (status, got) = call(&request, "GET", &path, &token, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(got["data"]["lines"], inv["lines"]);

        // Only the deliveries asked for, on the dates given; another tenant
        // has invoiced nothing yet.
        let other = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let body = json!({
            "invoice_date": "2026-10-18",
            "due_date": "2026-11-30",
            "delivery_ids": [Fixture::SecondDelivery.id(), Fixture::SecondDelivery.id()],
        });
        let (status, resp) = invoice_order(&request, &other, Fixture::SalesOrder, body).await;
        assert_eq!(status, 201, "{resp}");
        let inv = &resp["data"];
        assert_eq!(inv["invoice_date"], "2026-10-18");
        assert_eq!(inv["due_date"], "2026-11-30");
        assert_eq!(inv["total"], "1300000.00");
        assert_eq!(inv["lines"].as_array().unwrap().len(), 1);
        assert_eq!(
            inv["lines"][0]["delivery_line_id"],
            Fixture::SecondDeliveryLine.id()
        );

        // Without a due date, it follows the invoice date given.
        let third = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let (status, resp) = invoice_order(
            &request,
            &third,
            Fixture::SalesOrder,
            json!({"invoice_date": "2026-10-18"}),
        )
        .await;
        assert_eq!(status, 201, "{resp}");
        let due = NaiveDate::from_ymd_opt(2026, 11, 17).unwrap();
        assert_eq!(resp["data"]["due_date"], due.to_string());

        // The same Idempotency-Key gives the same invoice, not a refusal.
        let fourth = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let path = format!("/v1/sales/orders/{}/invoice", Fixture::SalesOrder.id());
        let (status, first) = call(
            &request,
            "POST",
            &path,
            &fourth,
            Some(json!({})),
            Some("so-invoice-1"),
        )
        .await;
        assert_eq!(status, 201, "{first}");
        let (status, again) = call(
            &request,
            "POST",
            &path,
            &fourth,
            Some(json!({})),
            Some("so-invoice-1"),
        )
        .await;
        assert_eq!(status, 201, "{again}");
        assert_eq!(again["data"]["id"], first["data"]["id"]);
    })
    .await;
}
