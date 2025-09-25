
/* A trait is unsafe when at least one of it's methods has some invariant
 * that the compiler can't verify.
 * eg. For Sync and Send, compiler impls those traits automatically for types
 * that are composed entirely of other types that impl Send and Sync
 * If you impl a type that doesn't impl Send or Sync (like a raw pointer)
 * and you want to MARK IT as Send or Sync, you must use unsafe
 */

unsafe trait Foo {
    // methods go here
}

unsafe impl Foo for i32 {
    //method implementations go here
}

fn main() {
}
