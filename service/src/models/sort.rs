use super::SortField;

/// `?sort=`: a field, with `-` in front for descending.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sort {
    pub field: SortField,
    pub descending: bool,
}

impl Default for Sort {
    /// Newest first.
    fn default() -> Self {
        Self {
            field: SortField::CreatedAt,
            descending: true,
        }
    }
}

impl Sort {
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        let (descending, name) = value
            .strip_prefix('-')
            .map_or((false, value), |name| (true, name));
        let field = match name {
            "created_at" => SortField::CreatedAt,
            "invoice_date" => SortField::InvoiceDate,
            "due_date" => SortField::DueDate,
            "number" => SortField::Number,
            _ => return None,
        };
        Some(Self { field, descending })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_field_and_its_direction() {
        assert_eq!(
            Sort::parse("-due_date"),
            Some(Sort {
                field: SortField::DueDate,
                descending: true
            })
        );
        assert_eq!(
            Sort::parse("number"),
            Some(Sort {
                field: SortField::Number,
                descending: false
            })
        );
        assert_eq!(Sort::parse("amount"), None);
    }
}
