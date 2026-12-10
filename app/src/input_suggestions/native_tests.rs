use super::NativeCompletionGridLayout;

#[test]
fn column_order_moves_down_before_moving_right() {
    let layout = NativeCompletionGridLayout::new(40, 400., 100., false);
    assert_eq!((layout.rows, layout.columns), (10, 4));
    assert_eq!(layout.index(0, 1), 10);
    assert_eq!(layout.position(21), (1, 2));
    assert_eq!(layout.neighbor(1, 1, 0, 40), 11);
    assert_eq!(layout.neighbor(9, 0, 1, 40), 0);
}

#[test]
fn rows_first_follows_the_shells_horizontal_order() {
    let layout = NativeCompletionGridLayout::new(40, 400., 100., true);
    assert_eq!(layout.index(1, 0), 4);
    assert_eq!(layout.position(7), (1, 3));
    assert_eq!(layout.neighbor(3, 0, 1, 40), 7);
    assert_eq!(layout.neighbor(3, 1, 0, 40), 0);
}

#[test]
fn navigation_skips_empty_cells_in_the_last_column() {
    let layout = NativeCompletionGridLayout::new(33, 400., 100., false);
    assert_eq!(layout.neighbor(25, 1, 0, 33), 7);
    assert_eq!(layout.neighbor(32, 0, 1, 33), 27);
    assert_eq!(layout.neighbor(0, -1, 0, 33), 27);
}

#[test]
fn narrow_panes_and_long_names_use_one_column() {
    let narrow = NativeCompletionGridLayout::new(100, 120., 200., false);
    assert_eq!((narrow.rows, narrow.columns), (100, 1));
    let wide = NativeCompletionGridLayout::new(100, 800., 200., false);
    assert_eq!((wide.rows, wide.columns), (25, 4));
    assert_eq!(wide.position(99), (24, 3));
}

#[test]
fn small_lists_are_vertical_and_do_not_stretch_cells() {
    for count in [2, 8] {
        let layout = NativeCompletionGridLayout::new(count, 1800., 120., false);
        assert_eq!((layout.rows, layout.columns), (count, 1));
        assert_eq!(layout.cell_width, 120.);
    }
    let larger = NativeCompletionGridLayout::new(16, 1800., 120., false);
    assert_eq!((larger.rows, larger.columns), (8, 2));
    assert_eq!(larger.cell_width * larger.columns as f32, 240.);
}
