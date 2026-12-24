// Five-by-seven type cells. Each effect supplies its own scale, motion and alphabet.
@if(ASCII_POWERS) const enabled = true;
@if(!ASCII_POWERS) const enabled = false;

@if(ASCII_COARSE) const coarse = true;
@if(!ASCII_COARSE) const coarse = false;
@if(ASCII_FINE) const fine = true;
@if(!ASCII_FINE) const fine = false;

fn mark(uv: vec2<f32>, grid: vec2<f32>, time: f32, family: u32) -> f32 {
    let pos = uv * grid * select(select(1.0, 0.72, coarse), 1.45, fine);
    let cell = vec2<u32>(max(floor(pos), vec2<f32>(0.0)));
    let xy = vec2<u32>(floor(fract(pos) * vec2<f32>(5.0, 7.0)));
    let seed = cell.x * 17u + cell.y * 13u;
    let tick = u32(max(floor(time * 4.0), 0.0));
    var glyph = 0x002f200u; // +
    if family == 0u { // horizontal current: -, =, >
        glyph = array<u32, 3>(0x000f000u, 0x00e0e00u, 0x0421240u)[(cell.x + cell.y * 2u + 3u - tick % 3u) % 3u];
    } else if family == 1u { // cinders: slash, fork, rising point
        glyph = array<u32, 4>(0x0011248u, 0x0084421u, 0x004aa00u, 0x0006400u)[(seed + tick) % 4u];
    } else if family == 2u { // starlight: rings, crosses and sparks
        glyph = array<u32, 4>(0x0069960u, 0x002f200u, 0x004ae40u, 0x0004000u)[(seed + tick / 2u) % 4u];
    } else { // vapor: sparse staggered dots, commas and tildes
        glyph = array<u32, 4>(0x0000048u, 0x0005a00u, 0x0000020u, 0x0040040u)[(seed + tick / 3u) % 4u];
    }
    if xy.x >= 4u { return 0.0; }
    return f32((glyph >> ((6u - xy.y) * 4u + 3u - xy.x)) & 1u);
}

fn ink(color: vec4<f32>, uv: vec2<f32>, grid: vec2<f32>, time: f32, family: u32) -> vec4<f32> {
    if !enabled { return color; }
    let coverage = mark(uv, grid, time, family);
    let muted = mix(vec3<f32>(dot(color.rgb, vec3<f32>(0.24, 0.62, 0.14))), color.rgb, 0.56);
    // Additive portals encode brightness in RGB; blended surfaces use alpha.
    return vec4<f32>(muted * mix(0.13, 1.28, coverage), color.a * mix(0.22, 1.0, coverage));
}
