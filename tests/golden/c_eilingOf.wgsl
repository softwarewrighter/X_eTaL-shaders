fn ceilingOf(x: vec4<f32>) -> vec4<i32> {
    return -vec4<i32>(floor(-x));
}
