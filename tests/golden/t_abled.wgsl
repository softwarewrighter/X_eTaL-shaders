fn tabled(a: vec2<f32>, b: vec3<f32>) -> array<f32, 6> {
    return array<f32, 6>(a.x * b.x, a.x * b.y, a.x * b.z, a.y * b.x, a.y * b.y, a.y * b.z);
}
