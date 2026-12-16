fn comparisons(x: vec3<f32>) -> vec3<bool> {
    let and = (x >= vec3<f32>(2.0)) & (x != vec3<f32>(3.0));
    return (x < vec3<f32>(1.0)) | and;
}
