{
    use crate::components::table::{Table, TableColumn};

    let files = window.use_state(cx, |_, _| [false, true]);
    let mut table = Table::new()
        .column(TableColumn::new("File"))
        .column(TableColumn::new("Size").align_end());
    for (index, (name, size)) in [("main.rs", "4 KB"), ("Cargo.toml", "1 KB")].into_iter().enumerate() {
        let files = files.clone();
        let checked = files.read(cx)[index];
        let select = Checkbox::new(name, name, checked)
            .on_change(move |value, _, cx| {
                files.update(cx, |rows, cx| {
                    rows[index] = *value;
                    cx.notify();
                });
            });
        let row = [select.into_any_element(), gpui::div().child(size).into_any_element()];
        table = if checked { table.selected_row(row) } else { table.row(row) };
    }
    gpui::div().w_full().max_w(gpui::px(370.)).child(table)
}
