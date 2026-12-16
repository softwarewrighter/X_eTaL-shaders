fn wholePower(x: vec3<f32>) -> vec3<f32> {
    return pow3_vec3(x);
}

fn pow3_vec3(x: vec3<f32>) -> vec3<f32> {
    let x2 = x * x;
    return x2 * x;
}
