fn elementary(x: vec3<f32>) -> vec3<f32> {
    return exp(x) + (log(x) + (sqrt(x) + sin(x) * cos(x)));
}
