fn boolean(b: bool, x: f32) -> f32 {
    return select(x, -x, !b);
}
