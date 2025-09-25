

/* When you use generic type parameters, you can define a default
 * concrete type for the generic type.
 * so implementors don't need to specificy a concrete type if default works
 * impl'd with <PlaceHolderType=ConcreteType> syntax
 */

use std::ops::Add;

#[derive(Debug, Copy, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}
 
/* Here, we overload the Add operator from the std library!
 * the default generic type is within the Add trait
 * trait Add<Rhs=Self> {
 *     type Output;
 *     fn add(self, rhs: Rhs) -> Self::Output;
 * }
 * "Right hand side" defaults to self!
 *  impl add for Point used default for Rhs
 */

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

fn main() {
    assert_eq!{
        Point { x: 1, y: 0 } + Point { x: 2, y: 3 },
        Point { x: 3, y: 3 }
    };

}

