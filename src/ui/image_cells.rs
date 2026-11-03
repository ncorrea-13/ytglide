// Copyright (c) 2026 Nicolás Correa
// SPDX-License-Identifier: GPL-3.0-or-later

use ratatui::buffer::{Buffer, Cell, CellDiffOption};
use ratatui::layout::Position;

#[derive(Default)]
pub(crate) struct ImageCells(Vec<Position>);

impl ImageCells {
    pub(crate) fn release_stale(&mut self, buf: &mut Buffer) {
        for &position in &self.0 {
            if let Some(cell) = buf.cell_mut(position)
                && cell.diff_option == CellDiffOption::None
            {
                cell.set_diff_option(CellDiffOption::AlwaysUpdate);
            }
        }
        self.0 = buf
            .area
            .positions()
            .filter(|&position| is_image_cell(&buf[position]))
            .collect();
    }
}

fn is_image_cell(cell: &Cell) -> bool {
    matches!(
        cell.diff_option,
        CellDiffOption::Skip | CellDiffOption::ForcedWidth(_)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::layout::Rect;

    fn image_frame(area: Rect, image: Rect) -> Buffer {
        let mut buf = Buffer::empty(area);
        for position in image.positions() {
            buf[position].set_diff_option(CellDiffOption::Skip);
        }
        buf
    }

    #[test]
    fn cells_left_by_a_moved_image_are_repainted_once() {
        let area = Rect::new(0, 0, 6, 4);
        let mut cells = ImageCells::default();
        let mut first = image_frame(area, Rect::new(0, 0, 2, 2));
        cells.release_stale(&mut first);

        let mut moved = image_frame(area, Rect::new(0, 1, 2, 2));
        cells.release_stale(&mut moved);
        let prev = Buffer::empty(area);
        let repainted: Vec<_> = prev.diff(&moved).iter().map(|(x, y, _)| (*x, *y)).collect();
        assert_eq!(repainted, [(0, 0), (1, 0)]);

        let mut still = image_frame(area, Rect::new(0, 1, 2, 2));
        cells.release_stale(&mut still);
        assert!(prev.diff(&still).is_empty());
    }
}
