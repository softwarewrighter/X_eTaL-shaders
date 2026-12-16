fn extremes(x: vec3<f32>, y: vec3<f32>) -> vec3<f32> {
    return max(x, y) - -min(x, abs(y));
}
