fn along(m: array<f32, 6>) -> array<f32, 5> {
    let maxr = vec2<f32>(max(m[0], max(m[1], m[2])), max(m[3], max(m[4], m[5])));
    let addr = vec3<f32>(m[0] + m[3], m[1] + m[4], m[2] + m[5]);
    return array<f32, 5>(addr.x, addr.y, addr.z, maxr.x, maxr.y);
}
