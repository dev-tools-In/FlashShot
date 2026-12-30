use flashshot::*;
pub struct Editor {
    pub frame: Image,
    pub region: Option<Rect>,
    pub start: Option<Point>,
    pub mouse: Point,
    pub tool: Tool,
    pub marks: Vec<Mark>,
    pub annotate: bool,
}
impl Editor {
    pub fn new(frame: Image, annotate: bool) -> Self {
        Self {
            frame,
            region: None,
            start: None,
            mouse: (0, 0),
            tool: Tool::Arrow,
            marks: vec![],
            annotate,
        }
    }
    pub fn down(&mut self, p: Point) {
        if self.region.is_none_or(|r| r.hit(p)) {
            self.start = Some(p);
            self.mouse = p;
        }
    }
    pub fn preview(&self) -> Option<Rect> {
        if self.region.is_some() {
            return self.region;
        }
        let (w, h) = (self.frame.w, self.frame.h);
        let edge = |(x, y): Point| {
            (
                if x == w - 1 { w } else { x },
                if y == h - 1 { h } else { y },
            )
        };
        selection(edge(self.start?), edge(self.mouse), w, h)
    }
    fn current_mark(&self) -> Option<Mark> {
        let r = self.region?;
        let within = |p| {
            let (x, y) = r.local(p);
            if self.tool == Tool::Cover {
                (
                    if x == r.w - 1 { r.w } else { x },
                    if y == r.h - 1 { r.h } else { y },
                )
            } else {
                (x, y)
            }
        };
        let a = within(self.start?);
        let b = within(self.mouse);
        (a != b).then_some(Mark(self.tool, a, b))
    }
    pub fn up(&mut self, p: Point, shift: bool) -> bool {
        self.mouse = p;
        if self.start.is_none() {
            return false;
        }
        if let Some(mark) = self.current_mark() {
            self.marks.push(mark);
        }
        let quick = self.region.is_none() && !shift && !self.annotate;
        self.region = self.preview();
        self.start = None;
        quick && self.region.is_some()
    }
    pub fn output(&self) -> Option<Image> {
        let mut im = self.frame.crop(self.region?);
        for mark in self.marks.iter().copied().chain(self.current_mark()) {
            im.paint(mark)
        }
        Some(im)
    }
    pub fn undo(&mut self) {
        self.marks.pop();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn editor() -> Editor {
        Editor::new(Image::blank(20, 16, 0xff00).unwrap(), false)
    }
    #[test]
    fn quick_and_shift_take_different_paths() {
        for shift in [true, false] {
            let mut e = editor();
            e.down((13, 10));
            assert_eq!(e.up((3, 2), shift), !shift);
            let out = e.output().unwrap();
            assert_eq!((out.w, out.h), (10, 8));
        }
    }
    #[test]
    fn cancel_click_does_not_export() {
        let mut e = editor();
        e.down((4, 4));
        assert!(!e.up((4, 4), false));
        assert!(e.output().is_none());
    }
    #[test]
    fn edit_coordinates_and_undo() {
        let mut e = editor();
        e.down((5, 5));
        e.up((12, 12), true);
        e.tool = Tool::Cover;
        e.down((6, 6));
        e.up((24, 24), false);
        let out = e.output().unwrap();
        assert_eq!(out.pixels[48], 0x161923);
        assert_eq!(out.pixels[0], 0xff00);
        e.undo();
        assert_eq!(e.output().unwrap().pixels[48], 0xff00);
    }
    #[test]
    fn physical_edges_include_the_final_row_and_column() {
        for (a, b) in [((0, 0), (19, 15)), ((19, 15), (0, 0))] {
            let mut e = editor();
            e.down(a);
            assert!(e.up(b, false));
            let im = e.output().unwrap();
            assert_eq!((im.w, im.h), (20, 16));
        }
        let mut e = editor();
        e.down((19, 15));
        assert!(!e.up((19, 15), false));
    }
}
