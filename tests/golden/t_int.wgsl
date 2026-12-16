fn tint(n: vec3<f32>, l: vec3<f32>, c: vec3<f32>) -> vec3<f32> {
    return c * max(0.0, dot(n, l));
}
