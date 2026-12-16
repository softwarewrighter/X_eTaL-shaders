fn place(m: mat4x4<f32>, p: vec3<f32>) -> vec4<f32> {
    return m * vec4<f32>(p, 1.0);
}
