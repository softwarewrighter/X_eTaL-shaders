fn unit(n: vec3<f32>) -> vec3<f32> {
    return n / sqrt(dot(n, n));
}
