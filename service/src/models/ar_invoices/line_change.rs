use crate::models::invoice_lines::NewLine;

/// A line of a change to a draft: `id` (API id, `invl-`) names a stored line
/// to keep, and no `id` makes a new line entered by hand.
#[derive(Debug, Clone)]
pub struct LineChange {
    pub id: Option<String>,
    pub line: NewLine,
}
