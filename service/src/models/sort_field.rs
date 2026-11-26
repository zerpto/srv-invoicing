/// What a list of invoices or bills can be sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortField {
    CreatedAt,
    InvoiceDate,
    DueDate,
    Number,
}
