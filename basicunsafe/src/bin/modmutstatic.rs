

/* If two threads are accessing the same mutable global variable, there can be
 * a data race. Static variables are set at compile time, 
 * (has a fixed address in memory) and are not like
 * heap allocated variables. Has a 'static lifetime
 * Constants on the other hand, are allowed to duplicate their data whenever used
 * statics can also be mutable (but unsafely)
 * compiler will not allow you to create references to a mutable static variable
 * reference to static mutable variables can only be created via raw pointers
 */
static HELLO_WORLD: &str = "Hello, world!";

static mut COUNTER: u32 = 0;

fn main() {
    println!("name is: {HELLO_WORLD}");

    unsafe {
        /* SAFETY Again, only called from single thread in main */
        add_to_count(3);
        println!("COUNTER: {}", *(&raw const COUNTER));
    }
}

/* SAFETY  Calling this from more than one thread is undfined behavior!
 */
unsafe fn add_to_count(inc: u32) {
    unsafe {
        COUNTER += inc;
    }
}
