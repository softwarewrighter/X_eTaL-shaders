fn negativeDivisor(i: i32) -> i32 {
    return floor_div(i, -2) + 100 * floor_mod(i, -3);
}

fn floor_div(a: i32, b: i32) -> i32 {
    let inexact = a % b != 0;
    return a / b - i32(inexact && ((a < 0) != (b < 0)));
}

fn floor_mod(a: i32, b: i32) -> i32 {
    let r = a % b;
    return select(r, r + b, r != 0 && ((r < 0) != (b < 0)));
}
