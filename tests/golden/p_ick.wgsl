fn pick(s: f32, a: vec3<f32>, b: vec3<f32>) -> vec3<f32> {
    return select(b, a, s > 0.5);
}
