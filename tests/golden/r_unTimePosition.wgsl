fn runTimePosition(x: vec3<f32>, i: f32) -> f32 {
    return x[i32(floor(i)) - 1];
}
