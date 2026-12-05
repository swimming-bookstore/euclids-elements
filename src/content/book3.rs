use super::{h, s, Proposition};
use crate::figure::{book3_prop1, book3_prop2, book3_prop3, book3_prop4, book3_prop5};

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

pub const PROP_3: Proposition = Proposition {
    book: 3,
    number: 3,
    enunciation: "In a circle, if any straight-line through the center cuts in half any straight-line not through the center then it also cuts it at right-angles. And (conversely) if it cuts it at right-angles then it also cuts it in half.",
    figure: book3_prop3,
    phrases: &[
        s(1, "Let *circle(ABC)* be a circle, and, within it, let some straight-line through the center, *CD*, cut in half some straight-line not through the center, *AB*, at the point *F*."),
        s(1, "I say that (*CD*) also cuts (*AB*) at right-angles."),
        s(2, "For let the center of the circle *circle(ABC)* have been found, and let it be (at point) *E*, and let *EA* and *EB* have been joined.{[Prop. 3.1]}"),
        s(3, "And since *AF* is equal to *FB*, and *FE* (is) common, two (sides of triangle *triangle(AFE)*) [are] equal to two (sides of triangle *triangle(BFE)*)."),
        s(3, "And the base *EA* (is) equal to the base *EB*."),
        s(3, "Thus, angle *angle(AFE)* is equal to angle *angle(BFE)*.{[Prop. 1.8]}"),
        s(3, "And when a straight-line stood upon (another) straight-line makes adjacent angles (which are) equal to one another, each of the equal angles is a right-angle.{[Def. 1.10]}"),
        s(3, "Thus, *angle(AFE)* and *angle(BFE)* are each right-angles."),
        s(3, "Thus, the (straight-line) *CD*, which is through the center and cuts in half the (straight-line) *AB*, which is not through the center, also cuts (*AB*) at right-angles."),
        s(4, "And so let *CD* cut *AB* at right-angles."),
        s(4, "I say that it also cuts (*AB*) in half."),
        s(4, "That is to say, that *AF* is equal to *FB*."),
        s(5, "For, with the same construction, since *EA* is equal to *EB*, angle *angle(EAF)* is also equal to *angle(EBF)*.{[Prop. 1.5]}"),
        s(5, "And the right-angle *angle(AFE)* is also equal to the right-angle *angle(BFE)*."),
        s(5, "Thus, *triangle(EAF)* and *triangle(EFB)* are two triangles having two angles equal to two angles, and one side equal to one side—(namely), their common (side) *EF*, subtending one of the equal angles."),
        s(5, "Thus, they will also have the remaining sides equal to the (corresponding) remaining sides.{[Prop. 1.26]}"),
        s(5, "Thus, *AF* (is) equal to *FB*."),
        s(6, "Thus, in a circle, if any straight-line through the center cuts in half any straight-line not through the center then it also cuts it at right-angles."),
        s(6, "And (conversely) if it cuts it at right-angles then it also cuts it in half."),
        s(6, "(Which is) the very thing it was required to show."),
    ],
};

pub const PROP_4: Proposition = Proposition {
    book: 3,
    number: 4,
    enunciation: "In a circle, if two straight-lines, which are not through the center, cut one another then they do not cut one another in half.",
    figure: book3_prop4,
    phrases: &[
        s(1, "Let *circle(ABCD)* be a circle, and within it, let two straight-lines, *AC* and *BD*, which are not through the center, cut one another at (point) *E*."),
        s(1, "I say that they do not cut one another in half."),
        s(2, "For, if possible, let them cut one another in half, such that *AE* is equal to *EC*, and *BE* to *ED*."),
        s(2, "And let the center of the circle *circle(ABCD)* have been found, and let it be (at point) *F*, and let *FE* have been joined.{[Prop. 3.1]}"),
        s(3, "Therefore, since some straight-line through the center, *FE*, cuts in half some straight-line not through the center, *AC*, it also cuts it at right-angles.{[Prop. 3.3]}"),
        s(3, "Thus, *angle(FEA)* is a right-angle."),
        s(3, "Again, since some straight-line *FE* cuts in half some straight-line *BD*, it also cuts it at right-angles.{[Prop. 3.3]}"),
        s(3, "Thus, *angle(FEB)* (is) a right-angle."),
        s(3, "But *angle(FEA)* was also shown (to be) a right-angle."),
        s(3, "Thus, *angle(FEA)* (is) equal to *angle(FEB)*, the lesser to the greater."),
        s(3, "The very thing is impossible."),
        s(3, "Thus, *AC* and *BD* do not cut one another in half."),
        s(4, "Thus, in a circle, if two straight-lines, which are not through the center, cut one another then they do not cut one another in half."),
        s(4, "(Which is) the very thing it was required to show."),
    ],
};

pub const PROP_5: Proposition = Proposition {
    book: 3,
    number: 5,
    enunciation: "If two circles cut one another then they will not have the same center.",
    figure: book3_prop5,
    phrases: &[
        s(1, "For let the two circles *circle(ABC)* and *circle(CDG)* cut one another at points *B* and *C*."),
        s(1, "I say that they will not have the same center."),
        s(2, "For, if possible, let *E* be (the common center), and let *EC* have been joined, and let *EFG* have been drawn through (the two circles), at random."),
        s(2, "And since point *E* is the center of the circle *circle(ABC)*, *EC* is equal to *EF*."),
        s(2, "Again, since point *E* is the center of the circle *circle(CDG)*, *EC* is equal to *EG*."),
        s(2, "But *EC* was also shown (to be) equal to *EF*."),
        s(2, "Thus, *EF* is also equal to *EG*, the lesser to the greater."),
        s(2, "The very thing is impossible."),
        s(2, "Thus, point *E* is not the (common) center of the circles *circle(ABC)* and *circle(CDG)*."),
        s(3, "Thus, if two circles cut one another then they will not have the same center."),
        s(3, "(Which is) the very thing it was required to show."),
    ],
};

pub const PROPOSITIONS: &[Proposition] = &[PROP_1, PROP_2, PROP_3, PROP_4, PROP_5];
