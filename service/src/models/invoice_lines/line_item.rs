use std::{collections::HashMap, hash::BuildHasher};

use uuid::Uuid;

use super::{LineError, NewLine};
use crate::{grpc::peers::PeerItem, http::IdKind};

/// The item a line names, which must be an active item of the tenant; `None`
/// when the line names none.
pub(super) fn line_item<'a, S: BuildHasher>(
    line: &NewLine,
    items: &'a HashMap<Uuid, PeerItem, S>,
) -> Result<Option<(Uuid, &'a PeerItem)>, LineError> {
    let Some(api_id) = &line.item_id else {
        return Ok(None);
    };
    IdKind::Item
        .ids()
        .parse(api_id)
        .and_then(|id| {
            items
                .get(&id)
                .filter(|item| item.active)
                .map(|item| (id, item))
        })
        .map(Some)
        .ok_or(LineError::UnknownItem)
}
