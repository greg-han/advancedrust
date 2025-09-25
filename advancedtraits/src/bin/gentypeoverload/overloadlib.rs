
use std::ops::Add;

struct Millimeters(u32);
struct Meters(u32);

/* Here we overloaded Add from stdlib AND changed it's default type to 
 * Meters with impl Add<Meters>
 * so this will add two separate types!
 *
 * default type parameters are used in two main ways:
 * extend a type without breaking existing code
 * allow customization in specific cases most users won't need
 *
 * if you add a type to an existing trait, the default allows extension
 * of the trait functionality without breaking existing impl code
 */
impl Add<Meters> for Millimeters {
    type Output = Millimeters;

    fn add(self, other:Meters) -> Millimeters {
        Millimeters(self.0 + (other.0 * 1000))
    }

}
