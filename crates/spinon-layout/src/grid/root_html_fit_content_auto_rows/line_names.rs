use crate::GridContainerInput;

pub(super) fn are_empty(container: &GridContainerInput) -> bool {
    container
        .columns_line_names
        .iter()
        .chain(&container.rows_line_names)
        .all(Vec::is_empty)
}

#[cfg(test)]
mod tests {
    use super::are_empty;
    use crate::GridContainerInput;

    #[test]
    fn accepts_canonical_empty_line_name_groups() {
        let container = GridContainerInput {
            columns: vec![crate::GridTrackSize::LengthPx(40.0)],
            rows: vec![crate::GridTrackSize::LengthPx(10.0)],
            columns_line_names: vec![Vec::new(), Vec::new()],
            rows_line_names: vec![Vec::new(), Vec::new()],
            ..GridContainerInput::default()
        };

        assert!(are_empty(&container));
    }

    #[test]
    fn rejects_empty_string_members_in_column_or_row_line_name_groups() {
        let columns_container = GridContainerInput {
            columns_line_names: vec![vec![String::new()]],
            ..GridContainerInput::default()
        };
        assert!(!are_empty(&columns_container));

        let rows_container = GridContainerInput {
            rows_line_names: vec![vec![String::new()]],
            ..GridContainerInput::default()
        };
        assert!(!are_empty(&rows_container));
    }
}
