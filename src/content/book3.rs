use super::{h, s, Proposition};
use crate::figure::{book3_prop1, book3_prop2};

pub const PROP_1: Proposition = Proposition {
    book: 3,
    number: 1,
    enunciation: "To find the center of a given circle.",
    figure: book3_prop1,
    phrases: &[
        s(1, "Let *circle(ABC)* be the given circle."),
        s(1, "So it is required to find the center of circle *circle(ABC)*."),
        // Fitzpatrick's PDF cites Prop. 1.9 for both bisections. I.9 cuts an
        // angle in half; the construction cuts a straight-line in half, which
        // is I.10.
        s(2, "Let some straight-line *AB* have been drawn through (*circle(ABC)*), at random, and let (*AB*) have been cut in half at point *D*.{[Prop. 1.10]}"),
        s(2, "And let *DC* have been drawn from *D*, at right-angles to *AB*.{[Prop. 1.11]}"),
        s(2, "And let (*CD*) have been drawn through to *E*."),
        s(2, "And let *CE* have been cut in half at *F*.{[Prop. 1.10]}"),
        s(2, "I say that (point) *F* is the center of the [circle] *circle(ABC)*."),
        s(3, "For (if) not then, if possible, let *G* (be the center of the circle), and let *GA*, *GD*, and *GB* have been joined."),
        s(3, "And since *AD* is equal to *DB*, and *DG* (is) common, the two (straight-lines) *AD*, *DG* are equal to the two (straight-lines) *BD*, *DG*, respectively."),
        s(3, "And the base *GA* is equal to the base *GB*."),
        s(3, "For (they are both) radii."),
        s(3, "Thus, angle *angle(ADG)* is equal to angle *angle(GDB)*.{[Prop. 1.8]}"),
        s(3, "And when a straight-line stood upon (another) straight-line make adjacent angles (which are) equal to one another, each of the equal angles is a right-angle.{[Def. 1.10]}"),
        s(3, "Thus, *angle(GDB)* is a right-angle."),
        s(3, "And *angle(FDB)* is also a right-angle."),
        s(3, "Thus, *angle(FDB)* (is) equal to *angle(GDB)*, the greater to the lesser."),
        s(3, "The very thing is impossible."),
        s(3, "Thus, (point) *G* is not the center of the circle *circle(ABC)*."),
        s(3, "So, similarly, we can show that neither is any other (point) except *F*."),
        s(4, "Thus, point *F* is the center of the [circle] *circle(ABC)*."),
        h(5, "# Corollary"),
        s(6, "So, from this, (it is) manifest that if any straight-line in a circle cuts any (other) straight-line in half, and at right-angles, then the center of the circle is on the former (straight-line)."),
        s(6, "(Which is) the very thing it was required to do."),
    ],
};

pub const PROP_2: Proposition = Proposition {
    book: 3,
    number: 2,
    enunciation: "If two points are taken at random on the circumference of a circle then the straight-line joining the points will fall inside the circle.",
    figure: book3_prop2,
    phrases: &[
        s(1, "Let *circle(ABC)* be a circle, and let two points *A* and *B* have been taken at random on its circumference."),
        s(1, "I say that the straight-line joining *A* to *B* will fall inside the circle."),
        s(2, "For (if) not then, if possible, let it fall outside (the circle), like *AEB* (in the figure)."),
        s(2, "And let the center of the circle *circle(ABC)* have been found, and let it be (at point) *D*.{[Prop. 3.1]}"),
        s(2, "And let *DA* and *DB* have been joined, and let *DFE* have been drawn through."),
        s(3, "Therefore, since *DA* is equal to *DB*, the angle *angle(DAE)* (is) thus also equal to *angle(DBE)*.{[Prop. 1.5]}"),
        s(3, "And since in triangle *triangle(DAE)* the one side, *AEB*, has been produced, angle *angle(DEB)* (is) thus greater than *angle(DAE)*.{[Prop. 1.16]}"),
        s(3, "And *angle(DAE)* (is) equal to *angle(DBE)*.{[Prop. 1.5]}"),
        s(3, "Thus, *angle(DEB)* (is) greater than *angle(DBE)*."),
        s(3, "And the greater angle is subtended by the greater side.{[Prop. 1.19]}"),
        s(3, "Thus, *DB* (is) greater than *DE*."),
        s(3, "And *DB* (is) equal to *DF*."),
        s(3, "Thus, *DF* (is) greater than *DE*, the lesser than the greater."),
        s(3, "The very thing is impossible."),
        s(3, "Thus, the straight-line joining *A* to *B* will not fall outside the circle."),
        s(3, "So, similarly, we can show that neither (will it fall) on the circumference itself."),
        s(3, "Thus, (it will fall) inside (the circle)."),
        s(4, "Thus, if two points are taken at random on the circumference of a circle then the straight-line joining the points will fall inside the circle."),
        s(4, "(Which is) the very thing it was required to show."),
    ],
};

pub const PROPOSITIONS: &[Proposition] = &[PROP_1, PROP_2];
