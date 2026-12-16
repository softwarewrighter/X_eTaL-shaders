fn safeUnit(n: vec3<f32>) -> vec3<f32> {
    return n / max(0.0001, sqrt(dot(n, n)));
}
