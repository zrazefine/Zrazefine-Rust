fn post(input: PostInput) -> vec4<f32> {
    let y = dot(input.color.rgb, vec3<f32>(0.30, 0.59, 0.11));
    return vec4<f32>(vec3<f32>(y), input.color.a);
}
