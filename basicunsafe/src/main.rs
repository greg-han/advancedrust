use std::slice;


fn main() {

    let mut num = 5;

    /* You can create raw pointers in safe code, you just can't 
     * dereference them outside of an unsafe block.
     * note that these are both pointing to where num is stored
     * ownership rust does no allow mutable and immutable reference at same time
     * This can create a data race! 
     */
    let r1 = &raw const num;
    let r2 = &raw mut num;

    /* Using arbitrary memory. Can point to anything or create seg fault
     */
    let address = 0x012345usize;
    let r = address as *const i32;

    /* Example of code that might crash. arbitrary memory up to 10k items
     * let values: &[i32] = unsafe { slice::from_raw_parts_mut(r, 10000) };
     * Nothing "owns" the arbitrary location at address either
     */

    unsafe {
        dangerous();
        println!("r1 is: {}", *r1);
        println!("r2 is: {}", *r2);
    }


    let mut vector = vec![1, 2, 3, 4, 5, 6];
    let (left, right) = split_at_mut(&mut vector, 3);

}

unsafe fn dangerous() {}

fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    //gets the raw pointer of a slice returns type *mut i32
    let ptr = values.as_mut_ptr();

    //This assertion makes it safe! will not point outside of the vec
    assert!(mid <= len);

    /* The compiler has an arrow because we try to borrow the value twice
     * once in the fn signature, and once in the return.
     * we know it's safe, but rust doesn't, so this is an example of
     * safe code wrapped around an unsafe block
     * (&mut values[..mid], &mut values[mid..])
     */

    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            /* ptr.add(mid) "adds" and starts from mid in the new slice
             * that slice::from_raw_parts_mut() creates
             * note that it starts from one point up to an "index"
             * not a field of the slice itself
             */
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}
