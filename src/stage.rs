//! Tuval ve üstüne eğik, esnemiş, dönmüş resim basma. Renkler önceden çarpılmış BGRA.

/// Alfası bundan küçük piksel görünmez; tıklamayı da yakalamasın diye sıfırlanır.
const MIN_ALPHA: u8 = 3;

#[derive(Default)]
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    /// Sol üst köşenin ekrandaki yeri.
    pub left: i32,
    pub top: i32,
    pub px: Vec<u8>,
}

#[derive(Clone, Copy)]
pub struct Picture<'a> {
    pub w: i32,
    pub h: i32,
    pub px: &'a [u8],
}

/// 2x3 dönüşüm: resim pikselinden ekrana.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub x: f32,
    pub y: f32,
}

impl Affine {
    pub const fn shift(x: f32, y: f32) -> Self {
        Affine { a: 1.0, b: 0.0, c: 0.0, d: 1.0, x, y }
    }

    pub const fn scale(sx: f32, sy: f32) -> Self {
        Affine { a: sx, b: 0.0, c: 0.0, d: sy, x: 0.0, y: 0.0 }
    }

    /// Artı açı saat yönündedir (y aşağı arttığı için).
    pub fn turn(angle: f32) -> Self {
        let (s, c) = angle.sin_cos();
        Affine { a: c, b: -s, c: s, d: c, x: 0.0, y: 0.0 }
    }

    /// Önce `first`, sonra `self` uygulanır.
    pub fn after(self, first: Affine) -> Self {
        let (p, q) = self.apply(first.x, first.y);
        Affine {
            a: self.a * first.a + self.b * first.c,
            b: self.a * first.b + self.b * first.d,
            c: self.c * first.a + self.d * first.c,
            d: self.c * first.b + self.d * first.d,
            x: p,
            y: q,
        }
    }

    pub fn apply(&self, x: f32, y: f32) -> (f32, f32) {
        (self.a * x + self.b * y + self.x, self.c * x + self.d * y + self.y)
    }

    fn inverse(&self) -> Option<Affine> {
        let det = self.a * self.d - self.b * self.c;
        if !det.is_finite() || det.abs() < 1.0e-5 {
            return None;
        }
        let (a, b, c, d) = (self.d / det, -self.b / det, -self.c / det, self.a / det);
        Some(Affine { a, b, c, d, x: -(a * self.x + b * self.y), y: -(c * self.x + d * self.y) })
    }
}

impl Canvas {
    pub fn reset(&mut self, left: i32, top: i32, w: i32, h: i32) {
        (self.left, self.top, self.w, self.h) = (left, top, w.clamp(1, 4096), h.clamp(1, 4096));
        let needed = (self.w * self.h * 4) as usize;
        if self.px.len() == needed {
            self.px.fill(0);
        } else {
            self.px.clear();
            self.px.resize(needed, 0);
        }
    }

    /// Resmi ekran koordinatlı dönüşümle basar. `clip`: bu ekran y'sinin altı çizilmez.
    pub fn draw(&mut self, pic: Picture, m: Affine, alpha: f32, clip: Option<f32>) {
        let m = Affine::shift(-self.left as f32, -self.top as f32).after(m);
        let Some(inv) = m.inverse() else { return };
        let (pw, ph) = (pic.w as f32, pic.h as f32);
        if pic.px.len() < (pic.w * pic.h * 4) as usize || alpha <= 0.0 {
            return;
        }
        let corners = [m.apply(0.0, 0.0), m.apply(pw, 0.0), m.apply(0.0, ph), m.apply(pw, ph)];
        let low = |f: fn(&(f32, f32)) -> f32| corners.iter().map(f).fold(f32::MAX, f32::min);
        let high = |f: fn(&(f32, f32)) -> f32| corners.iter().map(f).fold(f32::MIN, f32::max);
        let x0 = (low(|c| c.0).floor() as i32 - 1).max(0);
        let x1 = (high(|c| c.0).ceil() as i32 + 1).min(self.w);
        let y0 = (low(|c| c.1).floor() as i32 - 1).max(0);
        let mut y1 = (high(|c| c.1).ceil() as i32 + 1).min(self.h);
        if let Some(c) = clip {
            y1 = y1.min(c.round() as i32 - self.top);
        }
        // Küçültürken pikseller atlanmasın diye alan ortalaması alınır.
        let shrink = inv.a.hypot(inv.c).max(inv.b.hypot(inv.d));
        let n = (shrink.round() as i32).clamp(1, 5);
        let share = 1.0 / (n * n) as f32;
        let alpha = alpha.min(1.0);
        if n == 1 {
            let row_bytes = pic.w as usize * 4;
            for y in y0..y1 {
                let (mut u, mut v) = inv.apply(x0 as f32 + 0.5, y as f32 + 0.5);
                u -= 0.5;
                v -= 0.5;
                let dst_row = (y * self.w) as usize * 4;
                for x in x0..x1 {
                    let (fu, fv) = (u.floor(), v.floor());
                    let (sx, sy) = (fu as i32, fv as i32);
                    if sx >= -1 && sy >= -1 && sx < pic.w && sy < pic.h {
                        let mut sum = [0.0f32; 4];
                        let hit = if sx >= 0 && sy >= 0 && sx + 1 < pic.w && sy + 1 < pic.h {
                            let i00 = sy as usize * row_bytes + sx as usize * 4;
                            let i10 = i00 + 4;
                            let i01 = i00 + row_bytes;
                            let i11 = i01 + 4;
                            if (pic.px[i00 + 3] | pic.px[i10 + 3] | pic.px[i01 + 3] | pic.px[i11 + 3]) == 0 {
                                false
                            } else {
                                let (fx, fy) = (u - fu, v - fv);
                                let (ix, iy) = (1.0 - fx, 1.0 - fy);
                                let (w00, w10, w01, w11) = (ix * iy, fx * iy, ix * fy, fx * fy);
                                for c in 0..4 {
                                    sum[c] = f32::from(pic.px[i00 + c]) * w00
                                        + f32::from(pic.px[i10 + c]) * w10
                                        + f32::from(pic.px[i01 + c]) * w01
                                        + f32::from(pic.px[i11 + c]) * w11;
                                }
                                true
                            }
                        } else {
                            sample(&pic, u, v, &mut sum);
                            true
                        };
                        if hit {
                            let a = sum[3] * alpha;
                            if a >= f32::from(MIN_ALPHA) {
                                let i = dst_row + x as usize * 4;
                                let keep = 1.0 - a / 255.0;
                                for (d, s) in self.px[i..i + 4].iter_mut().zip(sum) {
                                    *d = (s * alpha + f32::from(*d) * keep).round().min(255.0) as u8;
                                }
                            }
                        }
                    }
                    u += inv.a;
                    v += inv.c;
                }
            }
            return;
        }
        for y in y0..y1 {
            for x in x0..x1 {
                let mut sum = [0.0f32; 4];
                for j in 0..n {
                    for i in 0..n {
                        let (u, v) = inv.apply(
                            x as f32 + (i as f32 + 0.5) / n as f32,
                            y as f32 + (j as f32 + 0.5) / n as f32,
                        );
                        sample(&pic, u - 0.5, v - 0.5, &mut sum);
                    }
                }
                let a = sum[3] * share * alpha;
                if a < f32::from(MIN_ALPHA) {
                    continue;
                }
                let i = ((y * self.w + x) * 4) as usize;
                let keep = 1.0 - a / 255.0;
                for (d, s) in self.px[i..i + 4].iter_mut().zip(sum) {
                    *d = (s * share * alpha + f32::from(*d) * keep).round().min(255.0) as u8;
                }
            }
        }
    }

    /// Yumuşak kenarlı elips (gölge, toz). Merkez ekranda, `rgb` düz renk.
    pub fn blob(&mut self, x: f32, y: f32, rx: f32, ry: f32, rgb: [u8; 3], alpha: f32, soft: f32) {
        if !(rx > 0.0 && ry > 0.0 && alpha > 0.0) {
            return;
        }
        let (cx, cy) = (x - self.left as f32, y - self.top as f32);
        let bgr = [rgb[2], rgb[1], rgb[0]];
        for py in ((cy - ry).floor() as i32).max(0)..((cy + ry).ceil() as i32 + 1).min(self.h) {
            for px in ((cx - rx).floor() as i32).max(0)..((cx + rx).ceil() as i32 + 1).min(self.w) {
                let d = ((px as f32 + 0.5 - cx) / rx).hypot((py as f32 + 0.5 - cy) / ry);
                let a = ((1.0 - d) / soft.max(0.01)).clamp(0.0, 1.0) * alpha;
                if a * 255.0 < f32::from(MIN_ALPHA) {
                    continue;
                }
                let i = ((py * self.w + px) * 4) as usize;
                for (c, d) in self.px[i..i + 4].iter_mut().enumerate() {
                    let s = if c == 3 { 255.0 } else { f32::from(bgr[c]) };
                    *d = (s * a + f32::from(*d) * (1.0 - a)).round() as u8;
                }
            }
        }
    }

    /// Dönmüş dolu dikdörtgen (kâğıt parçası). `w`, `h` tam boy.
    pub fn slab(&mut self, x: f32, y: f32, w: f32, h: f32, angle: f32, rgb: [u8; 3], alpha: f32) {
        let (cx, cy) = (x - self.left as f32, y - self.top as f32);
        let (sin, cos) = angle.sin_cos();
        let r = w.hypot(h) * 0.5 + 1.0;
        let bgr = [rgb[2], rgb[1], rgb[0]];
        for py in ((cy - r).floor() as i32).max(0)..((cy + r).ceil() as i32).min(self.h) {
            for px in ((cx - r).floor() as i32).max(0)..((cx + r).ceil() as i32).min(self.w) {
                let (dx, dy) = (px as f32 + 0.5 - cx, py as f32 + 0.5 - cy);
                let (u, v) = ((dx * cos + dy * sin).abs(), (dy * cos - dx * sin).abs());
                // Kenarda yarım piksellik yumuşatma.
                let edge = (w * 0.5 - u + 0.5).min(h * 0.5 - v + 0.5).clamp(0.0, 1.0);
                let a = edge * alpha.clamp(0.0, 1.0);
                if a * 255.0 < f32::from(MIN_ALPHA) {
                    continue;
                }
                let i = ((py * self.w + px) * 4) as usize;
                for (c, d) in self.px[i..i + 4].iter_mut().enumerate() {
                    let s = if c == 3 { 255.0 } else { f32::from(bgr[c]) };
                    *d = (s * a + f32::from(*d) * (1.0 - a)).round() as u8;
                }
            }
        }
    }
}

/// Çift doğrusal örnekleme; resmin dışı saydamdır.
fn sample(p: &Picture, u: f32, v: f32, out: &mut [f32; 4]) {
    let (fu, fv) = (u.floor(), v.floor());
    let (x, y) = (fu as i32, fv as i32);
    if x < -1 || y < -1 || x >= p.w || y >= p.h {
        return;
    }
    let (fx, fy) = (u - fu, v - fv);
    for (dx, dy, k) in [
        (0, 0, (1.0 - fx) * (1.0 - fy)),
        (1, 0, fx * (1.0 - fy)),
        (0, 1, (1.0 - fx) * fy),
        (1, 1, fx * fy),
    ] {
        let (x, y) = (x + dx, y + dy);
        if k > 0.0 && x >= 0 && y >= 0 && x < p.w && y < p.h {
            let i = ((y * p.w + x) * 4) as usize;
            for (o, s) in out.iter_mut().zip(&p.px[i..i + 4]) {
                *o += f32::from(*s) * k;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid(c: &Canvas) -> bool {
        c.px.as_chunks::<4>().0.iter().all(|p| p[..3].iter().all(|v| *v <= p[3]))
    }

    fn center(c: &Canvas) -> (f32, f32, f32) {
        let (mut x, mut y, mut n) = (0.0, 0.0, 0.0);
        for (i, p) in c.px.as_chunks::<4>().0.iter().enumerate() {
            let a = f32::from(p[3]) / 255.0;
            x += (i as i32 % c.w) as f32 * a;
            y += (i as i32 / c.w) as f32 * a;
            n += a;
        }
        (x / n, y / n, n)
    }

    #[test]
    fn draws_where_asked_and_keeps_area() {
        let dot = vec![255u8; 20 * 20 * 4];
        let pic = Picture { w: 20, h: 20, px: &dot };
        let mut c = Canvas::default();
        c.reset(100, 200, 80, 80);
        let m = Affine::shift(140.0, 240.0).after(Affine::turn(0.7)).after(Affine::shift(-10.0, -10.0));
        c.draw(pic, m, 1.0, None);
        let (x, y, n) = center(&c);
        assert!((x - 39.5).abs() < 0.3 && (y - 39.5).abs() < 0.3, "{x} {y}");
        assert!((n - 400.0).abs() < 25.0 && valid(&c), "{n}");
        // Kırpma çizgisinin altı boş kalır.
        c.reset(100, 200, 80, 80);
        c.draw(pic, m, 1.0, Some(240.0));
        assert!(c.px[(41 * 80 * 4) as usize..].iter().all(|b| *b == 0));
    }

    #[test]
    fn shrinking_averages_and_edges_are_safe() {
        let px: Vec<u8> = (0..64 * 64).flat_map(|i| [if i % 2 == 0 { 255 } else { 0 }; 4]).collect();
        let mut c = Canvas::default();
        c.reset(0, 0, 40, 40);
        c.draw(Picture { w: 64, h: 64, px: &px }, Affine::shift(4.0, 4.0).after(Affine::scale(0.25, 0.25)), 1.0, None);
        let mid = c.px[((12 * 40 + 12) * 4) as usize];
        assert!((90..=165).contains(&mid), "{mid}");
        for m in [
            Affine::shift(-500.0, 9000.0),
            Affine::scale(0.0, 1.0),
            Affine::shift(f32::NAN, 0.0),
            Affine::shift(-30.0, -30.0).after(Affine::scale(9.0, 9.0)),
        ] {
            c.draw(Picture { w: 64, h: 64, px: &px }, m, 0.5, Some(20.0));
        }
        c.blob(20.0, 20.0, 60.0, 10.0, [10, 20, 30], 0.6, 0.5);
        c.slab(38.0, 2.0, 12.0, 8.0, 0.4, [250, 240, 200], 0.9);
        assert!(valid(&c));
    }

    #[test]
    fn reset_reuses_same_sized_buffer_and_clears() {
        let mut c = Canvas::default();
        c.reset(0, 0, 16, 16);
        let ptr = c.px.as_ptr();
        c.px.fill(77);
        c.reset(10, 20, 16, 16);
        assert_eq!(c.px.as_ptr(), ptr);
        assert!(c.px.iter().all(|b| *b == 0));
    }
}
