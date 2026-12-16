fn saturate(x: vec3<f32>) -> vec3<f32> {
    return max(vec3<f32>(0.0), min(vec3<f32>(1.0), x));
}
