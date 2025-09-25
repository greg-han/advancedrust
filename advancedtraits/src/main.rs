use std::fmt;

/* Supertraits: sometimes you want a trait that depends on another trait.
 * for a type to impl one trait, you also require that it impls the second
 * The trait your trait is relying on is called a supertrait of your trait
 * (Kind of like super)
 */

fn main() {
    let p = Point { x: 20, y: 50 };
    p.outline_print();
}

/* By default, Point does not impl Display, 
 * so this will not compile without impl display!
 * (see below)
 */
struct Point {
    x: i32,
    y: i32,
}
impl OutlinePrint for Point{}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
/* Display is a supertrait of OutlinePrint 
 * OutlinePrint will only work for types that also impl Display and
 * provide the functionality that OutlinePrint needs
 * syntax is TraitOne: TraitTwo
 */
trait OutlinePrint: fmt::Display{
    fn outline_print(&self) {
        /*Because of supertrait Display, we can use to_string() */
        let output = self.to_string();
        let len = output.len();
        println!("{}", "*".repeat(len + 4));
        println!("*{}*", " ".repeat(len + 2));
        println!("* {output} *");
        println!("*{}*", " ".repeat(len + 2));
        println!("{}", "*".repeat(len + 4));
    }
}


