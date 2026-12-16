fn branch(x: f32) -> f32 {
    return select(0.0, sqrt(x), x > 0.0);
}
