fn lambert(n: vec3<f32>, l: vec3<f32>, c: vec3<f32>, a: f32) -> vec3<f32> {
    return c * (a + (1.0 - a) * max(0.0, dot(n, l)));
}
