fn checker(uv: vec2<f32>) -> i32 {
    let fl = vec2<i32>(floor(uv * 8.0));
    return floor_mod(fl.x + fl.y, 2);
}

fn floor_mod(a: i32, b: i32) -> i32 {
    let r = a % b;
    return select(r, r + b, r != 0 && ((r < 0) != (b < 0)));
}
