fn fifth(x: f32) -> f32 {
    return pow5(x);
}

fn pow5(x: f32) -> f32 {
    let x2 = x * x;
    let x4 = x2 * x2;
    return x4 * x;
}
