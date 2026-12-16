fn gradient(uv: vec2<f32>, t: f32) -> vec4<f32> {
    return vec4<f32>(uv, 0.5 + 0.5 * sin(t), 1.0);
}
