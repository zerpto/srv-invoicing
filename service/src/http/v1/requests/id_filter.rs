use uuid::Uuid;

use crate::http::IdKind;

/// An id filter of a list (`?customer_id=cus-...`). Anything that is not an id
/// of `kind` matches nothing, rather than being refused or ignored.
pub(super) fn id_filter(kind: IdKind, value: Option<&str>) -> Option<Uuid> {
    value.map(|value| kind.ids().parse(value).unwrap_or(Uuid::nil()))
}
