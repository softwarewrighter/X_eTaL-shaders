fn brdf(base: vec3<f32>, n: vec3<f32>, l: vec3<f32>, v: vec3<f32>, s: vec4<f32>) -> vec3<f32> {
    let max_ = max(0.0, dot(n, l));
    let add = l + v;
    let div = add / sqrt(dot(add, add));
    let max_2 = max(0.04, s.y);
    let max_3 = max(0.0001, dot(n, v));
    let sub = 1.0 - s.x;
    let add_2 = 0.04 * sub + base * s.x;
    let mul_7 = (1.0 - add_2) * pow5(1.0 - max(0.0, dot(v, div)));
    let add_3 = add_2 + mul_7;
    let pow_2 = pow4(max_2);
    let max_5 = max(0.0, dot(n, div));
    let add_4 = 1.0 + max_5 * (max_5 * (pow_2 - 1.0));
    let add_5 = max_2 + 1.0;
    let div_2 = add_5 * add_5 / 8.0;
    let sub_5 = 1.0 - div_2;
    let mul_14 = max_ / (div_2 + max_ * sub_5) * (max_3 / (div_2 + max_3 * sub_5));
    let mul_17 = add_3 * (mul_14 / (0.0001 + 4.0 * (max_ * max_3)));
    let mul_20 = pow_2 / (3.1415927 * (add_4 * add_4)) * mul_17;
    let add_9 = (1.0 - add_3) * (sub * base) + 3.1415927 * mul_20;
    return select(max_ * add_9, base * max_, s.w == 0.0);
}

fn pow4(x: f32) -> f32 {
    let x2 = x * x;
    let x4 = x2 * x2;
    return x4;
}

fn pow5(x: f32) -> f32 {
    let x2 = x * x;
    let x4 = x2 * x2;
    return x4 * x;
}
