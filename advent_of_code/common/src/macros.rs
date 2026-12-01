/// Evaluates an expression, prints how long it took, and returns its value.
///
/// ```ignore
/// let answer = perf!(part1(&data)); // prints "part1(&data) took 312.4µs"
/// ```
#[macro_export]
macro_rules! perf {
    ($expr:expr) => {{
        let start = ::std::time::Instant::now();
        let result = $expr;
        println!("{} took {:?}", stringify!($expr), start.elapsed());
        result
    }};
}
