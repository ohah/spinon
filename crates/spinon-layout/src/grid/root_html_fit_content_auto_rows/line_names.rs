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
        let mut container = GridContainerInput::default();
        container.columns = vec![crate::GridTrackSize::LengthPx(40.0)];
        container.rows = vec![crate::GridTrackSize::LengthPx(10.0)];
        container.columns_line_names = vec![Vec::new(), Vec::new()];
        container.rows_line_names = vec![Vec::new(), Vec::new()];

        assert!(are_empty(&container));
    }

    #[test]
    fn rejects_empty_string_members_in_column_or_row_line_name_groups() {
        let mut container = GridContainerInput::default();
        container.columns_line_names = vec![vec![String::new()]];
        assert!(!are_empty(&container));

        container.columns_line_names.clear();
        container.rows_line_names = vec![vec![String::new()]];
        assert!(!are_empty(&container));
    }
}
