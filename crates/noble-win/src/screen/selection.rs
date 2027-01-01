//! What mouse and keyboard mean while an area of the screen is selected.

use crate::monitors::Rect;

/// A click or a shaky hand draws less than this.
const MIN_SIDE: i32 = 8;

pub struct Selection {
    /// The whole screen.
    bounds: Rect,
    /// The corner that was set first.
    corner: Option<(i32, i32)>,
    pointer: (i32, i32),
}

impl Selection {
    pub fn new(bounds: Rect, pointer: (i32, i32)) -> Self {
        let mut selection = Self {
            bounds,
            corner: None,
            pointer,
        };
        selection.move_to(pointer);
        selection
    }

    pub fn move_to(&mut self, (x, y): (i32, i32)) {
        self.pointer = (
            x.clamp(self.bounds.x, (self.bounds.right() - 1).max(self.bounds.x)),
            y.clamp(self.bounds.y, (self.bounds.bottom() - 1).max(self.bounds.y)),
        );
    }

    /// The mouse button goes down.
    pub fn press(&mut self, at: (i32, i32)) {
        self.move_to(at);
        self.corner = Some(self.pointer);
    }

    /// The mouse button goes up. Returns the area unless it is too small, then everything starts again.
    pub fn release(&mut self, at: (i32, i32)) -> Option<Rect> {
        self.move_to(at);
        let area = self.large_enough();
        if area.is_none() {
            self.corner = None;
        }
        area
    }

    /// Enter or space sets the first corner, and the second one when it is far enough away.
    pub fn confirm(&mut self) -> Option<Rect> {
        if self.corner.is_some() {
            return self.large_enough();
        }
        self.corner = Some(self.pointer);
        None
    }

    /// From one corner to the other, with the pixels below both.
    pub fn area(&self) -> Option<Rect> {
        let ((ax, ay), (bx, by)) = (self.corner?, self.pointer);
        Some(Rect::new(ax.min(bx), ay.min(by), (ax - bx).abs() + 1, (ay - by).abs() + 1))
    }

    pub fn pointer(&self) -> (i32, i32) {
        self.pointer
    }

    fn large_enough(&self) -> Option<Rect> {
        self.area().filter(|area| area.w >= MIN_SIDE && area.h >= MIN_SIDE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A second monitor on the left and a bit higher.
    const SCREEN: Rect = Rect::new(-1920, -200, 3840, 1280);

    #[test]
    fn a_frame_can_be_drawn_in_every_direction() {
        for (from, to) in [((-100, 50), (199, 149)), ((199, 149), (-100, 50)), ((-100, 149), (199, 50))] {
            let mut selection = Selection::new(SCREEN, (0, 0));
            assert_eq!(selection.area(), None);
            selection.press(from);
            selection.move_to((10, 60));
            assert_eq!(selection.release(to), Some(Rect::new(-100, 50, 300, 100)));
        }
    }

    #[test]
    fn a_click_selects_nothing() {
        let mut selection = Selection::new(SCREEN, (0, 0));
        selection.press((10, 10));
        assert_eq!(selection.release((300, 12)), None, "wide but flat");
        assert_eq!(selection.area(), None, "the next frame starts again");
        assert_eq!(selection.release((400, 400)), None, "a button that went down elsewhere");
    }

    #[test]
    fn nothing_leaves_the_screen() {
        let mut selection = Selection::new(SCREEN, (5000, 5000));
        assert_eq!(selection.pointer(), (1919, 1079));
        selection.press((-9000, -9000));
        assert_eq!(selection.release((9000, 9000)), Some(SCREEN));
    }

    #[test]
    fn the_keyboard_sets_one_corner_after_the_other() {
        let mut selection = Selection::new(SCREEN, (100, 100));
        assert_eq!(selection.confirm(), None);
        assert_eq!(selection.confirm(), None, "both at the same place");
        selection.move_to((119, 109));
        assert_eq!(selection.confirm(), Some(Rect::new(100, 100, 20, 10)));
    }
}
