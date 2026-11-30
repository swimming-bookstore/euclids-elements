//! Book III plates. Fitzpatrick’s English figure, not a redraw.

use super::geom::{Place, V2};
use super::Diagram;

/// III.1 — Fitzpatrick English plate (Elements PDF p. 71).
///
/// Find the center of a given circle. ABC is the circle. AB is a chord drawn
/// through it at random, cut in half at D. DC is drawn from D at right-angles
/// to AB and produced to E on the circle. F cuts CE in half, and F is the
/// center. G is the center assumed for the reductio, inside the circle and
/// off the diameter. GA, GD, and GB are joined.
///
/// One scale AB = 100. The plate circle has radius 0.6408 of AB, and F is its
/// center, 0.4000 of AB above the chord. CE is the diameter, plumb through D,
/// so the angle at D is a right-angle. G is 0.7000 of AB across and 0.4200 up,
/// the plate point, not a point on the circumference. Vertex letters sit on
/// the measured tip→glyph heading.
pub fn book3_prop1() -> Diagram {
    let mut d = Diagram::new();
    // PDF p. 71, the English figure. AB is the chord, 106.68 pt. D is the
    // midpoint. The diameter CE is plumb through D, and F is the center.
    let ab = 100.0;
    // The plate radius is 0.6408 of AB. F, the center, is 0.4000 of AB above
    // the chord, so C is a radius above F and E a radius below.
    let r = 64.08085344132085;
    let fd = 40.0;
    d.put("A", V2::new(0.0, 0.0), Place::Deg(-177.5));
    d.level("D", "A", ab / 2.0, Place::Deg(-130.2));
    d.level("B", "A", ab, Place::Deg(-2.2));
    d.plumb("F", "D", fd, Place::Deg(178.8));
    d.plumb("C", "D", fd + r, Place::Deg(95.0));
    d.plumb("E", "D", fd - r, Place::Deg(-97.0));
    d.put("G", V2::new(70.0, 42.0), Place::Deg(91.5));
    // AB is cut at D, so AD and DB are the pieces the proof compares. An
    // unsplit stroke would walk those names across the cut. CE is cut at F
    // and at D. CF, FD, and DE are the pieces; the diameter is the chain.
    d.chain(&["A", "D", "B"]);
    d.chain(&["C", "F", "D", "E"]);
    d.join("G", "A");
    d.join("G", "D");
    d.join("G", "B");
    // Circle ABC, center F, through A. The name lights the circumference, not
    // the triangle the three letters would walk, and not the diameter.
    d.circle_r("ABC", "F", r);
    // The angle at D is the right-angle on the diameter. CE runs through F,
    // so the ray does not stop at the center. The angle at A of the reductio
    // is not spoken here. ADG and GDB are the two angles the proof compares.
    d.angle_far("D", "C");
    d.dots(&["A", "B", "C", "D", "E", "F", "G"]);
    d
}
