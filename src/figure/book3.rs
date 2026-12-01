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

/// III.2 — Fitzpatrick English plate (Elements PDF p. 72).
///
/// A chord joining two points on a circumference falls inside the circle. ABC
/// is the circle, and A and B are the two points. The chord AB is inside, and
/// the plate does not draw it. The reductio draws the joining line outside,
/// like AEB: one circular arc, not the chord, with E the outer point on it.
/// D is the center. DA and DB are joined, and DFE is drawn through. F is where
/// that ray meets the circumference, and E is where it meets the outer arc.
///
/// One scale, the radius = 100. A is on the left of the circle, B at the
/// bottom, C on the upper right — the three letters of the circumference. The
/// outer arc leaves A and meets B past the circle, on the lower left. Its
/// center is the plate center, not D, so the arc bulges out and E sits on it.
/// DA equals DB, both radii. Vertex letters sit on the measured tip→glyph
/// heading.
pub fn book3_prop2() -> Diagram {
    let mut d = Diagram::new();
    // PDF p. 72, the English figure. The circle has radius 72.82 pt. A is on
    // the left, B at the bottom, C up and to the right. The outer arc is a
    // second circle, center 0.1981 of the radius left of D and 0.2248 below,
    // radius 0.8020. E is where the ray from D at −122.35° meets that arc.
    let r = 100.0;
    d.put("D", V2::new(0.0, 0.0), Place::Deg(72.0));
    // A and B are the two cuts of the circumference and the outer arc, so the
    // radii meet the arc. The plate headings are −173.21° and −89.55°.
    d.polar("A", "D", r, -173.2082491934421, Place::Deg(154.4));
    d.polar("B", "D", r, -89.54573214475357, Place::Deg(-72.8));
    d.polar("C", "D", r, 45.0, Place::Deg(46.3));
    // The outer arc's center, from the three cubics, is 0.1981 of the radius
    // left of D and 0.2248 below, and the arc radius is 0.8020. The ray from D
    // at −122.35° meets that arc at E and the circumference at F, so D, F, and
    // E are one line. The coordinates are that intersection, not a heading
    // from the arc's center: a point of the outer circle on the ray's heading
    // is not on the ray.
    d.put("E", V2::new(-58.671694247281025, -92.641565419974), Place::Deg(-106.2));
    d.polar("F", "D", r, -122.34687090258385, Place::Deg(88.2));
    d.chain(&["D", "F", "E"]);
    d.join("D", "A");
    d.join("D", "B");
    // AEB is the outer arc. The via is the plate bend, −135° on that circle,
    // so the stroke leaves the circle and comes back at B. The chord AB is
    // inside, and the plate does not draw it.
    let via = V2::new(-76.51870883626442, -79.19648943677389);
    d.arc_named_cut("A", "B", via, &["E"]);
    // Circle ABC, center D, through A. The name lights the circumference.
    d.circle("ABC", "D", "A");
    // The angle at A is DAE, and AE is the outer arc, so the ray does not
    // stop at a chord. The angle at B is DBE, the same way.
    d.angle_far("A", "B");
    d.angle_far("B", "A");
    d.dots(&["A", "B", "C", "D", "E", "F"]);
    d
}
