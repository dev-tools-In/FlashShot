pub type Point = (i32, i32);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
#[derive(Clone, Debug)]
pub struct Image {
    pub w: i32,
    pub h: i32,
    pub pixels: Vec<u32>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tool {
    Cover,
    Box,
    Arrow,
}
#[derive(Clone, Copy, Debug)]
pub struct Mark(pub Tool, pub Point, pub Point);
pub fn selection((x, y): Point, (u, v): Point, w: i32, h: i32) -> Option<Rect> {
    let left = x.min(u).clamp(0, w);
    let top = y.min(v).clamp(0, h);
    let width = x.max(u).clamp(0, w) - left;
    let height = y.max(v).clamp(0, h) - top;
    (width > 0 && height > 0).then_some(Rect {
        x: left,
        y: top,
        w: width,
        h: height,
    })
}
impl Rect {
    pub fn hit(self, (x, y): Point) -> bool {
        (self.x..self.x + self.w).contains(&x) && (self.y..self.y + self.h).contains(&y)
    }
    pub fn local(self, (x, y): Point) -> Point {
        ((x - self.x).clamp(0, self.w), (y - self.y).clamp(0, self.h))
    }
}
impl Image {
    // Top-down BGRX for Win32. Keep allocations bounded even for extreme monitor configurations.
    pub fn blank(w: i32, h: i32, color: u32) -> Option<Self> {
        if !(1..=32768).contains(&w) || !(1..=32768).contains(&h) || w * h > 40_000_000 {
            return None;
        }
        Some(Self {
            w,
            h,
            pixels: vec![color; (w * h) as usize],
        })
    }
    pub fn crop(&self, r: Rect) -> Self {
        let mut out = Self::blank(r.w, r.h, 0).expect("valid crop");
        for (i, row) in out.pixels.chunks_exact_mut(r.w as usize).enumerate() {
            let start = ((r.y + i as i32) * self.w + r.x) as usize;
            row.copy_from_slice(&self.pixels[start..start + r.w as usize]);
        }
        out
    }
    fn fill(&mut self, a: Point, b: Point, color: u32) {
        if let Some(r) = selection(a, b, self.w, self.h) {
            for y in r.y..r.y + r.h {
                let i = (y * self.w + r.x) as usize;
                self.pixels[i..i + r.w as usize].fill(color);
            }
        }
    }
    fn line(&mut self, (x, y): Point, (u, v): Point) {
        let steps = (x - u).abs().max((y - v).abs()).max(1);
        for i in 0..=steps {
            let px = x + (u - x) * i / steps;
            let py = y + (v - y) * i / steps;
            self.fill((px - 2, py - 2), (px + 2, py + 2), 0xf34c36);
        }
    }
    pub fn paint(&mut self, Mark(t, a @ (x, y), b @ (u, v)): Mark) {
        match t {
            Tool::Cover => self.fill(a, b, 0x161923),
            Tool::Box => {
                for (p, q) in [(a, (u, y)), ((u, y), b), (b, (x, v)), ((x, v), a)] {
                    self.line(p, q);
                }
            }
            Tool::Arrow => {
                let angle = ((y - v) as f64).atan2((x - u) as f64);
                let len = (((x - u) as f64).hypot((y - v) as f64) * 0.4).min(22.);
                self.line(a, b);
                for alpha in [angle - 0.5, angle + 0.5] {
                    self.line(
                        b,
                        (
                            u + (alpha.cos() * len) as i32,
                            v + (alpha.sin() * len) as i32,
                        ),
                    );
                }
            }
        }
    }
    pub fn png(&self, out: impl std::io::Write) -> Result<(), png::EncodingError> {
        let mut enc = png::Encoder::new(out, self.w as u32, self.h as u32);
        enc.set_color(png::ColorType::Rgb);
        let mut writer = enc.write_header()?;
        let rgb: Vec<_> = self
            .pixels
            .iter()
            .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
            .collect();
        writer.write_image_data(&rgb)?;
        writer.finish()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Image {
        Image {
            w: 4,
            h: 3,
            pixels: (0..12).collect(),
        }
    }
    #[test]
    fn reversed_clipped_drag() {
        let r = selection((6, 9), (1, 1), 4, 3).unwrap();
        assert_eq!(
            r,
            Rect {
                x: 1,
                y: 1,
                w: 3,
                h: 2
            }
        );
        assert_eq!(sample().crop(r).pixels, [5, 6, 7, 9, 10, 11]);
        assert_eq!(
            selection((-8, -2), (1, 1), 4, 3).unwrap(),
            Rect {
                x: 0,
                y: 0,
                w: 1,
                h: 1
            }
        );
    }
    #[test]
    fn no_empty_regions() {
        assert!(selection((1, 0), (1, 3), 4, 3).is_none());
        assert!(selection((-5, -5), (-2, -3), 4, 3).is_none());
        assert!(Image::blank(i32::MAX, 2, 0).is_none());
    }
    #[test]
    fn mask_is_flattened_without_modifying_source() {
        let src = sample();
        let mut out = src.clone();
        out.paint(Mark(Tool::Cover, (4, 3), (1, 1)));
        assert_eq!(out.pixels[11], 0x161923);
        assert_eq!(src.pixels[11], 11);
        assert_eq!(out.pixels[4], 4);
    }
    #[test]
    fn png_is_opaque_rgb() {
        let mut bytes = vec![];
        let mut image = Image::blank(1, 1, 0x00332211).unwrap();
        image.png(&mut bytes).unwrap();
        let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
            .read_info()
            .unwrap();
        let mut rgb = [0; 3];
        reader.next_frame(&mut rgb).unwrap();
        assert_eq!(rgb, [0x33, 0x22, 0x11]);
        image.paint(Mark(Tool::Arrow, (0, 0), (0, 0)));
    }
}
