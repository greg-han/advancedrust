
/* Associated Types connect a type placeholder with a trait
 * such taht the trait method definitions can use these placeholder types
 * in their signatures.
 * The implementor of the trait will specificy the concrete type to be used
 * for that particular implementation.
 */

/* One example is the Iterator trait. 
 * Associated type is Item
 * Item is placeholder, and next will return Option<Self::Item>
 * when Iterator trait is implemented on a type, the implementor will
 * specify the concrete type for item and next will return Option
 * of that concrete type. This is different from Generics, where
 * it can be implemented for a type multiple times, changing the concrete
 * type of the generic type parameter each time. when using next
 * you'd have to provide type annotations to indicate which impl of Iterator
 * pub trait Iterator {
 *     type Item;
 *     fn next(&mut self) -> Option<Self::Item>;
 *}
 */

