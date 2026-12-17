use loco_rs::prelude::*;

use super::{BillError, Column, Entity};
use crate::models::{invoice_documents, Status};

/// An uploaded file of the tenant that no other bill that is not void uses, as the monolith's
/// `document`.
///
/// `bill_id` is the bill it is meant for, which may already hold it. Run inside the transaction
/// that stores the bill.
///
/// # Errors
///
/// `Ok(Err(..))` for an unknown or used file; the outer error is a failed
/// query.
pub(super) async fn check_document<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    document_id: Uuid,
    bill_id: Option<Uuid>,
) -> Result<Result<(), BillError>, DbErr> {
    if invoice_documents::Model::find_for_tenant(db, tenant_id, document_id)
        .await?
        .is_none()
    {
        return Ok(Err(BillError::UnknownDocument));
    }
    let mut used = Entity::find()
        .filter(Column::TenantId.eq(tenant_id))
        .filter(Column::DocumentId.eq(document_id))
        .filter(Column::Status.ne(Status::Void.as_str()));
    if let Some(bill_id) = bill_id {
        used = used.filter(Column::Id.ne(bill_id));
    }
    if used.count(db).await? > 0 {
        return Ok(Err(BillError::DocumentAlreadyUsed));
    }
    Ok(Ok(()))
}
