


/* extern facilitates the creation and use of a (FFI) Foreign Function Interface
 * that allows the definition of functions while enablin a different language
 * to call those functions. extern is generally unsafe.
 */
fn main() {
    /*The safe keyword allows abs() to be used without an unsafe block
     * but a call to safe doesn't automatically make it safe. it's like a
     * promise you are making to Rust, but it's still on you
    unsafe {
        println!("Absolute value of -3 according to C: {}", abs(-3));
    }
    */
   println!("Absolute value of -3 according to C: {}", abs(-3));
}

/* "C" defines which (ABI) application binary interface the external function uses
 * defines how to call the functions at the assembly level.
 * "C" is supported in Rust, and the rust reference will show all supported ABIs
 *  abs() is actually memory safe for any i32, so we can use the safe keyword 
 */
unsafe extern "C" {
    //fn abs(input: i32) -> i32;
    safe fn abs(input: i32) -> i32;
}

/* You can also call Rust from other languages, but must use no_mangle
 * mangling is when a compiler changes the name of an fn to a different name
 * that has more info for other parts of the compilation process.
 * every language mangles names, but to remain callable, we must now allow it
 * however, this can cause library collisions from other languages
 */
//extern requires unsafe only in the attribute
#[unsafe(no_mangle)]
pub extern "C" fn call_from_c() {
    println!("Just called a Rust function from C!");
}
