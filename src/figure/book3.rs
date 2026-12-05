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

/// III.3 — Fitzpatrick English plate (Elements PDF p. 73).
///
/// A diameter that bisects a chord not through the center cuts it at
/// right-angles, and conversely. ABC is the circle. E is the center. CD is
/// the diameter, plumb through E. AB is the chord, not through the center,
/// and F cuts it in half, so F is the foot of the perpendicular from E. EA
/// and EB are the radii the proof joins.
///
/// One scale, the radius = 100. The plate chord is 1.9001 of the radius, and
/// F is 0.3304 of the radius below the center, so the angle at F is a
/// right-angle. Vertex letters sit on the measured tip→glyph heading.
pub fn book3_prop3() -> Diagram {
    let mut d = Diagram::new();
    // PDF p. 73, the English figure. The circle is drawn at 65.86 pt, a hair
    // inside the chord ends. The plate circle is the compass circle through A,
    // so the radius is the distance from E to A, not that drawn stroke. AB is
    // the chord, 125.12 pt, and F is its midpoint. E, the center, is 21.76 pt
    // above the chord. CD is the diameter, plumb through E and F.
    let ab = 189.98134095068936;
    let ef = 33.03760000000012;
    // hypot of half the chord and the drop from the center. The thumbnail
    // parser has no hypot, so the value is written out.
    let r = 100.5719170102446;
    d.put("E", V2::new(0.0, 0.0), Place::Deg(58.7));
    d.put("F", V2::new(0.0, -ef), Place::Deg(-51.3));
    d.put("A", V2::new(-ab / 2.0, -ef), Place::Deg(-171.6));
    d.put("B", V2::new(ab / 2.0, -ef), Place::Deg(-1.4));
    d.plumb("C", "E", r, Place::Deg(99.9));
    d.plumb("D", "E", -r, Place::Deg(-94.0));
    // AB is cut at F, so AF and FB are the pieces the proof compares. An
    // unsplit stroke would walk those names across the cut. CD is the
    // diameter through E and F. CE, EF, and FD are the pieces.
    d.chain(&["A", "F", "B"]);
    d.chain(&["C", "E", "F", "D"]);
    d.join("E", "A");
    d.join("E", "B");
    // Circle ABC, center E, through A. The name lights the circumference.
    d.circle("ABC", "E", "A");
    // The angle at F is the right-angle on the diameter. CD runs through E,
    // so the ray does not stop at the center. AFE and BFE are the two angles
    // the proof compares. EAF and EBF are the angles at the circumference.
    d.angle_far("F", "C");
    d.angle_far("F", "D");
    d.dots(&["A", "B", "C", "D", "E", "F"]);
    d
}

/// III.4 — Fitzpatrick English plate (Elements PDF p. 74).
///
/// Two chords not through the center do not bisect one another. ABCD is the
/// circle. F is the center. AC and BD cut one another at E, inside the circle
/// and off the center. FE is joined. The reductio assumes E cuts each chord
/// in half, so FE would be perpendicular to both, which is impossible.
///
/// One scale, the radius = 100. The plate chords are the measured cuts of the
/// circumference, and E is their crossing, 0.4456 of the radius from F on the
/// plate heading. Vertex letters sit on the measured tip→glyph heading.
pub fn book3_prop4() -> Diagram {
    let mut d = Diagram::new();
    // PDF p. 74, the English figure. The circle has radius 70.81 pt. F is the
    // center. AC runs from the left of the circle to the lower right, BD from
    // the lower left to the upper right, and they cross at E. FE is the short
    // join from the center to that crossing.
    let r = 100.0;
    d.put("F", V2::new(0.0, 0.0), Place::Deg(94.4));
    // The plate headings, measured from F. The drawn circle stops a hair
    // inside the chord ends; the plate circle is the compass circle through
    // them, so each end sits on the circumference at its plate heading. A is
    // on the left, D upper right, B lower left, C lower right. E is the
    // crossing, not a point of the circumference, 0.4456 of the radius from F.
    d.polar("A", "F", r, 179.59410354821696, Place::Deg(170.7));
    d.polar("B", "F", r, -123.12585673822366, Place::Deg(-138.2));
    d.polar("C", "F", r, -44.99999994249302, Place::Deg(-22.5));
    d.polar("D", "F", r, 8.131000903790415, Place::Deg(17.6));
    // E is where the two chords cross. The plate crossing is that intersection,
    // 0.4456 of the radius from F, not a point placed on a heading of its own.
    d.meet("E", "A", "C", "B", "D", Place::Deg(-86.9));
    // AC is cut at E, so AE and EC are the pieces the reductio compares. BD
    // is cut at E the same way. An unsplit stroke would walk those names
    // across the cut. FE is the join from the center.
    d.chain(&["A", "E", "C"]);
    d.chain(&["B", "E", "D"]);
    d.join("F", "E");
    // Circle ABCD, center F, through A. The name lights the circumference.
    d.circle("ABCD", "F", "A");
    // FEA and FEB are the two right-angles the reductio claims. FE is the
    // join, not a ray of the chords, so the angles stop at the named ends.
    d.dots(&["A", "B", "C", "D", "E", "F"]);
    d
}

/// III.5 — Fitzpatrick English plate (Elements PDF p. 74).
///
/// Two circles that cut one another do not share a center. ABC is the
/// smaller circle, on the left. CDG is the larger, on the right and below.
/// They cut one another at B and C. E is the center assumed for the
/// reductio, inside both, and the center of neither. EC is joined to the
/// cut at C. EFG is drawn through at random: F is where that ray meets
/// ABC, and G is where it meets CDG, so EF is the lesser and EG the greater.
///
/// One scale, the radius of ABC = 100. CDG is 1.1503 of that. The centers
/// are not lettered: the plate does not mark them. A and D are the
/// circumference letters of the two circles. D sits in the lens, inside
/// ABC, on the arc of CDG. Vertex letters sit on the measured tip→glyph
/// heading.
pub fn book3_prop5() -> Diagram {
    let mut d = Diagram::new();
    // PDF p. 74, the English figure. Circle ABC is 55.34 pt. Circle CDG is
    // 63.66 pt, 1.1503 of ABC. Their centers are 30.36 pt apart, so the
    // circles cut one another. E is 0.390 of the radius of ABC from the
    // center of ABC, not on either center. EC is the join to the upper cut.
    // EFG leaves E at −43.67° and meets ABC at F, then CDG at G.
    let r = 100.0;
    // Sc is the center of ABC, Tc of CDG. Neither is a plate letter.
    d.pin("Sc", V2::new(-21.555266239141336, 35.27505294962379));
    d.pin("Tc", V2::new(14.859454087449022, -5.770599498763034));
    d.put("E", V2::new(0.0, 0.0), Place::Deg(162.0));
    // A is on ABC, on the plate heading from the center. D is on CDG, and
    // the letter sits inward, in the lens, not outside the stroke.
    d.polar("A", "Sc", r, 132.86908619276466, Place::Deg(132.9));
    d.put(
        "B",
        V2::new(-97.68818582098405, -29.561499672679275),
        Place::Deg(-139.5),
    );
    d.put(
        "C",
        V2::new(51.890182112286396, 103.14084784261648),
        Place::Deg(52.6),
    );
    d.polar(
        "D",
        "Tc",
        115.03468250942224,
        131.83895744678475,
        Place::Deg(-48.2),
    );
    // F and G are the cuts of the ray, not a heading of their own. F is the
    // letter to the right of the ray, so it does not sit on EFG.
    d.put(
        "F",
        V2::new(43.02771863126478, -41.073084324502986),
        Place::Deg(3.2),
    );
    d.put(
        "G",
        V2::new(93.75038730264359, -89.49155766623326),
        Place::Deg(-47.7),
    );
    // EFG is one straight-line, cut at F. EF and FG are the pieces the
    // proof compares. An unsplit stroke would walk the name across the cut.
    // EC is the join to the other circle.
    d.chain(&["E", "F", "G"]);
    d.join("E", "C");
    // Circle ABC, center Sc. Circle CDG, center Tc. Each name lights its own
    // circumference, not the triangle the three letters would walk.
    d.circle_r("ABC", "Sc", r);
    d.circle_r("CDG", "Tc", 115.03468250942224);
    d.dots(&["A", "B", "C", "D", "E", "F", "G"]);
    d
}
