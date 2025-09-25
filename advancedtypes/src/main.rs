
/* Newtype patterns allow you to implement traits on a type "outside"
 * or non-local to the crate (eg. a Vec<T>)
 * you would wrap it with a struct struct Wrapper(Vec<String>);
 * then impl fmt::Display for Wrapper {}
 * problem is you won't have access to Vec<T>'s methods, you could impl
 * the Deref trait for the Wrapper to get the inner type.
 * but then it would have ALL of Vec<T>'s methods any restriction
 * requires impl the methods yourself
 *
 * Newtypes can also be used to hide implementation details and provide
 * encapsulation.
 */

fn main() {
    /* type alias allows you to give a type another name */
    type Kilometers = i32;

    let x: i32 = 5;
    let y: Kilometers = 5;

    /* But it will not be a different type, just a different name */
    println!("x + y = {}", x + y);
}
