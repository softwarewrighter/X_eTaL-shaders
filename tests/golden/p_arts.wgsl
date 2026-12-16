fn parts(x: vec4<f32>) -> vec2<f32> {
    return x.xy * x.zw;
}
