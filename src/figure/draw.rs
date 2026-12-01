//! SVG plate: geometry is fitted; letters are a separate overlay.

use super::geom::{Place, V2};
use super::labels::{self, Label};
use super::plate::{self, Fit, Size};
use std::collections::HashMap;

pub(crate) enum Mark {
    Circle { id: String, c: V2, r: f64 },
    Seg { id: String, a: V2, b: V2 },
    /// Circular arc `a` → `b` through `via`.
    Arc { id: String, a: V2, b: V2, via: V2 },
    Dot { id: String, p: V2 },
}

#[derive(Default)]
pub(crate) struct Figure {
    marks: Vec<Mark>,
    labels: Vec<Label>,
    clip: Option<(V2, V2)>,
    /// Dash length as a fraction of the radius, for a dotted-ring id.
    ring_dash: HashMap<String, f64>,
}

impl Figure {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn clip_box(&mut self, min: V2, max: V2) {
        self.clip = Some((min, max));
    }

    pub(crate) fn circle(&mut self, id: impl Into<String>, c: V2, r: f64) {
        self.marks.push(Mark::Circle {
            id: id.into(),
            c,
            r,
        });
    }

    pub(crate) fn seg(&mut self, id: impl Into<String>, a: V2, b: V2) {
        self.marks.push(Mark::Seg {
            id: id.into(),
            a,
            b,
        });
    }

    pub(crate) fn arc(&mut self, id: impl Into<String>, a: V2, b: V2, via: V2) {
        self.marks.push(Mark::Arc {
            id: id.into(),
            a,
            b,
            via,
        });
    }

    /// Plate dash for a dotted ring, as a fraction of its radius.
    ///
    /// II.5 and II.6 are 0.150. II.7 (PDF p. 56) is 0.120. Unset rings keep
    /// 0.150, the step `svg` uses when this was not called.
    pub(crate) fn ring_dash(&mut self, id: &str, frac: f64) {
        self.ring_dash.insert(id.to_string(), frac);
    }

    pub(crate) fn dot(&mut self, id: impl Into<String>, p: V2) {
        self.marks.push(Mark::Dot { id: id.into(), p });
    }

    pub(crate) fn label_at(&mut self, id: impl Into<String>, at: V2, place: Place) {
        let id = id.into();
        if let Some(lab) = self.labels.iter_mut().find(|l| l.id == id) {
            lab.at = at;
            lab.place = place;
            return;
        }
        self.labels.push(Label {
            text: id.clone(),
            id,
            at,
            place,
            r_em: plate::LETTER_R,
            drop_em: 0.0,
        });
    }

    pub(crate) fn label_at_r(
        &mut self,
        id: impl Into<String>,
        at: V2,
        place: Place,
        r_em: f64,
    ) {
        self.label_at_r_drop(id, at, place, r_em, 0.0);
    }

    /// As `label_at_r`, then shift the letter center down by `drop_em`.
    /// The heading is unchanged; only the height moves.
    pub(crate) fn label_at_r_drop(
        &mut self,
        id: impl Into<String>,
        at: V2,
        place: Place,
        r_em: f64,
        drop_em: f64,
    ) {
        let id = id.into();
        self.labels.push(Label {
            text: id.clone(),
            id,
            at,
            place,
            r_em,
            drop_em,
        });
    }

    pub(crate) fn svg<S: AsRef<str>>(&self, on: &[S]) -> String {
        let lighting = !on.is_empty();
        let lit = |id: &str| on.iter().any(|p| p.as_ref() == id);
        let cls = |id: &str, extra: &str| {
            let state = if !lighting {
                ""
            } else if lit(id) {
                " on"
            } else {
                " dim"
            };
            format!("{extra}{state}")
        };
        let fit = self.fit();
        let marks: Vec<Mark> = self.marks.iter().map(|m| xform(m, fit)).collect();
        let clip = self.clip.map(|(a, b)| (fit.map(a), fit.map(b)));
        let labels: Vec<Label> = self
            .labels
            .iter()
            .map(|l| Label {
                id: l.id.clone(),
                text: l.text.clone(),
                at: fit.map(l.at),
                place: l.place,
                r_em: l.r_em,
                drop_em: l.drop_em,
            })
            .collect();
        let placed = labels::place(&marks, clip, &labels, fit.size);
        let vb = format!("0 0 {} {}", n(fit.size.w), n(fit.size.h));
        let mut out = String::new();
        out.push_str(&format!(
            r##"<div class="figure-frame" style="--fw:{};--fh:{};aspect-ratio: {} / {}">"##,
            n(fit.size.w),
            n(fit.size.h),
            n(fit.size.w),
            n(fit.size.h)
        ));
        out.push_str(&format!(
            r##"<svg class="figure" viewBox="{vb}" xmlns="http://www.w3.org/2000/svg" aria-hidden="true" preserveAspectRatio="xMidYMid meet">"##
        ));
        if let Some((cmin, cmax)) = clip {
            out.push_str(&format!(
                r##"<defs><clipPath id="fig-clip"><rect x="{}" y="{}" width="{}" height="{}"/></clipPath></defs>"##,
                n(cmin.x),
                n(fit.size.h - cmax.y),
                n(cmax.x - cmin.x),
                n(cmax.y - cmin.y)
            ));
        }
        let y = |v: f64| fit.size.h - v;
        out.push_str(&format!(
            r##"<g fill="none" stroke="#111" stroke-width="{}"{}>"##,
            n(plate::STROKE),
            if clip.is_some() {
                r##" clip-path="url(#fig-clip)""##
            } else {
                ""
            }
        ));
        for m in &marks {
            match m {
                Mark::Circle { id, c, r } => {
                    out.push_str(&format!(
                        r##"<circle class="{}" data-id="{}" cx="{}" cy="{}" r="{}"/>"##,
                        cls(id, "circ"),
                        id,
                        n(c.x),
                        n(y(c.y)),
                        n(*r),
                    ));
                }
                Mark::Arc { id, a, b, via } => {
                    if id.starts_with("hl-") && !id.starts_with("hl-plate-") && !lit(id) {
                        // A circumference highlight. Unlit, it would grey the circle.
                        // A plate arc (III.2's outer line) is ink, so it stays.
                    } else {
                        let d = if id.starts_with("circ-") {
                            arc_upper_d(*a, *b, *via, y)
                        } else {
                            arc_d(*a, *b, *via, y)
                        };
                        let dash = if id.starts_with("ring-") {
                            // Fitzpatrick's ring: dash and gap are a fraction of
                            // the radius. II.5 (PDF p. 54) is 0.150 — 2.34 pt on
                            // a 15.48 pt ring. II.7 (PDF p. 56) is 0.120. The CSS
                            // stroke shorthand resets dasharray, so the length is
                            // a custom property the ring rule reads. Butt caps: a
                            // round cap paints the open quadrant shut.
                            if let Some((c, r)) = circle3(*a, *b, *via) {
                                let _ = c;
                                let frac = self.ring_dash.get(id).copied().unwrap_or(0.150);
                                let step = r * frac;
                                format!(
                                    r#" style="--dash:{}" stroke-dasharray="{} {}" stroke-linecap="butt""#,
                                    n(step),
                                    n(step),
                                    n(step)
                                )
                            } else {
                                String::new()
                            }
                        } else {
                            String::new()
                        };
                        if let Some(d) = d {
                            out.push_str(&format!(
                                r##"<path class="{}" data-id="{}" d="{}" fill="none"{dash}/>"##,
                                cls(id, "arc"),
                                id,
                                d,
                                dash = dash,
                            ));
                        }
                    }
                }
                _ => {}
            }
        }
        out.push_str("</g>");
        // Lit strokes last. A dim segment that shares ink with a spoken line
        // (I.23: AG lies on AB) would otherwise paint grey over the red.
        let mut segs: Vec<&Mark> = marks
            .iter()
            .filter(|m| matches!(m, Mark::Seg { .. }))
            .collect();
        segs.sort_by_key(|m| match m {
            Mark::Seg { id, .. } => lit(id),
            _ => false,
        });
        out.push_str(&format!(
            r##"<g stroke="#111" stroke-width="{}" stroke-linecap="round">"##,
            n(plate::STROKE + 0.4)
        ));
        for m in &segs {
            if let Mark::Seg { id, a, b } = m {
                out.push_str(&format!(
                    r##"<line class="{}" data-id="{}" x1="{}" y1="{}" x2="{}" y2="{}"/>"##,
                    cls(id, "seg"),
                    id,
                    n(a.x),
                    n(y(a.y)),
                    n(b.x),
                    n(y(b.y))
                ));
            }
        }
        out.push_str("</g>");
        let mut dots: Vec<&Mark> = marks
            .iter()
            .filter(|m| matches!(m, Mark::Dot { .. }))
            .collect();
        dots.sort_by_key(|m| match m {
            Mark::Dot { id, .. } => lit(id),
            _ => false,
        });
        out.push_str(r##"<g fill="#111">"##);
        for m in &dots {
            if let Mark::Dot { id, p } = m {
                out.push_str(&format!(
                    r##"<circle class="{}" data-id="{}" cx="{}" cy="{}" r="{}"/>"##,
                    cls(id, "dot"),
                    id,
                    n(p.x),
                    n(y(p.y)),
                    n(plate::DOT)
                ));
            }
        }
        out.push_str("</g>");
        out.push_str("</svg>");
        out.push_str(&labels::layer(&placed, on, lighting, fit.size));
        out.push_str("</div>");
        out
    }

    fn fit(&self) -> Fit {
        let (min, max) = self.geom_box();
        let gw = (max.x - min.x).max(1.0);
        let gh = (max.y - min.y).max(1.0);
        let scale = 1000.0 / gw.max(gh);
        let size = Size {
            w: gw * scale + 2.0 * plate::MARGIN,
            h: gh * scale + 2.0 * plate::MARGIN,
        };
        let ox = plate::MARGIN - min.x * scale;
        let oy = plate::MARGIN - min.y * scale;
        Fit { ox, oy, scale, size }
    }

    fn geom_box(&self) -> (V2, V2) {
        if let Some((min, max)) = self.clip {
            return (min, max);
        }
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        let mut add = |p: V2| {
            min_x = min_x.min(p.x);
            min_y = min_y.min(p.y);
            max_x = max_x.max(p.x);
            max_y = max_y.max(p.y);
        };
        for m in &self.marks {
            match m {
                Mark::Circle { c, r, .. } => {
                    add(V2::new(c.x - r, c.y - r));
                    add(V2::new(c.x + r, c.y + r));
                }
                Mark::Seg { a, b, .. } => {
                    add(*a);
                    add(*b);
                }
                Mark::Arc { a, b, via, .. } => {
                    add(*a);
                    add(*b);
                    add(*via);
                }
                Mark::Dot { p, .. } => add(*p),
            }
        }
        if !min_x.is_finite() {
            return (V2::new(0.0, 0.0), V2::new(1.0, 1.0));
        }
        (V2::new(min_x, min_y), V2::new(max_x, max_y))
    }
}

fn xform(m: &Mark, fit: Fit) -> Mark {
    match m {
        Mark::Circle { id, c, r } => Mark::Circle {
            id: id.clone(),
            c: fit.map(*c),
            r: fit.dist(*r),
        },
        Mark::Seg { id, a, b } => Mark::Seg {
            id: id.clone(),
            a: fit.map(*a),
            b: fit.map(*b),
        },
        Mark::Arc { id, a, b, via } => Mark::Arc {
            id: id.clone(),
            a: fit.map(*a),
            b: fit.map(*b),
            via: fit.map(*via),
        },
        Mark::Dot { id, p } => Mark::Dot {
            id: id.clone(),
            p: fit.map(*p),
        },
    }
}

fn circle3(a: V2, b: V2, c: V2) -> Option<(V2, f64)> {
    let d = 2.0 * (a.x * (b.y - c.y) + b.x * (c.y - a.y) + c.x * (a.y - b.y));
    if d.abs() < 1e-9 {
        return None;
    }
    let a2 = a.x * a.x + a.y * a.y;
    let b2 = b.x * b.x + b.y * b.y;
    let c2 = c.x * c.x + c.y * c.y;
    let ux = (a2 * (b.y - c.y) + b2 * (c.y - a.y) + c2 * (a.y - b.y)) / d;
    let uy = (a2 * (c.x - b.x) + b2 * (a.x - c.x) + c2 * (b.x - a.x)) / d;
    let o = V2::new(ux, uy);
    Some((o, o.dist(a)))
}

fn arc_upper_d(a: V2, b: V2, via: V2, y: impl Fn(f64) -> f64) -> Option<String> {
    let (c, r) = circle3(a, b, via)?;
    let _ = c;
    // SVG y grows down, so the upper (y-up) arc takes sweep-flag 1.
    let chord = a.dist(b);
    let large = if via.y - a.y > chord / 2.0 { 1 } else { 0 };
    Some(format!(
        "M {} {} A {} {} 0 {} 1 {} {}",
        n(a.x),
        n(y(a.y)),
        n(r),
        n(r),
        large,
        n(b.x),
        n(y(b.y))
    ))
}

fn arc_d(a: V2, b: V2, via: V2, y: impl Fn(f64) -> f64) -> Option<String> {
    // Flags are taken in SVG coordinates. Computing them y-up and flipping
    // the sweep picked the other circle of the same radius: II.5's ring sat
    // in LG instead of in the gnomon NOP.
    let a = V2::new(a.x, y(a.y));
    let b = V2::new(b.x, y(b.y));
    let via = V2::new(via.x, y(via.y));
    let (c, r) = circle3(a, b, via)?;
    let ang = |p: V2| (p.y - c.y).atan2(p.x - c.x);
    let to_b = (ang(b) - ang(a)).rem_euclid(std::f64::consts::TAU);
    let to_via = (ang(via) - ang(a)).rem_euclid(std::f64::consts::TAU);
    let via_on_pos = to_via <= to_b;
    // Positive angle in y-down is clockwise on the plate = SVG sweep 1.
    let sweep_flag = if via_on_pos { 1 } else { 0 };
    let span = if via_on_pos {
        to_b
    } else {
        std::f64::consts::TAU - to_b
    };
    let large = if span > std::f64::consts::PI { 1 } else { 0 };
    Some(format!(
        "M {} {} A {} {} 0 {} {} {} {}",
        n(a.x),
        n(a.y),
        n(r),
        n(r),
        large,
        sweep_flag,
        n(b.x),
        n(b.y)
    ))
}

fn n(v: f64) -> String {
    let s = format!("{v:.2}");
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}
