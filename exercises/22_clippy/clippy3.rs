#[rustfmt::skip]
fn main() {
    let my_option: Option<&str> = None;
    // In the case of `Some`, we want to print its value.
    if let Some(value) = my_option {
        println!("{value}");
    }

    // Missing commas between elements.
    let my_arr = &[
        -1, -2, -3,
        -4, -5, -6,
    ];
    println!("My array! Here it is: {my_arr:?}");

    // Prefer `Vec::new()` (or `vec![]`) without an explicit type on the left when possible.
    let my_empty_vec = Vec::<i32>::new();
    println!("This Vec is empty, see? {my_empty_vec:?}");

    let mut value_a = 45;
    let mut value_b = 66;
    // Idiomatic swap.
    std::mem::swap(&mut value_a, &mut value_b);

    println!("value a: {value_a}; value b: {value_b}");
}
