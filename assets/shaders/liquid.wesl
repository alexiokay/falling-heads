import bevy_pbr::render::forward_io::VertexOutput;
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> effect: vec4<f32>;
// Isolated type strokes ride the flow. Most of the surface remains open.
fn floating_type(pos: vec2<f32>, lava: bool, coverage: f32) -> f32 {
    let c = floor(pos);
    let pick = fract(sin(dot(c,vec2<f32>(17.13,71.73)))*4375.13);
    if pick > coverage { return 0.0; }
    let xy = vec2<u32>(floor(fract(pos)*vec2<f32>(6.0,8.0)));
    if xy.x >= 4u || xy.y >= 7u { return 0.0; }
    let shape = u32(floor(pick * 13.0)) % 4u;
    var glyph = array<u32,4>(0x0005a00u,0x0000024u,0x000e0e0u,0x0000780u)[shape]; // ~ , = -
    if lava {glyph = array<u32,4>(0x0006960u,0x0020024u,0x0011248u,0x0084421u)[shape];} // o ; / backslash
    return f32((glyph >> ((6u-xy.y)*4u+3u-xy.x)) & 1u);
}
@fragment fn fragment(in:VertexOutput)->@location(0) vec4<f32> {
    let t=effect.x;
    if effect.y>1.5 {
        let p=in.uv*2.0-1.0;
        let wisps=0.5+0.5*sin(p.x*9.0+p.y*7.0-t*3.0+sin(p.y*8.0+t));
        var life = 1.0;
        @if(VERTEX_COLORS) { life = in.color.a; }
        let mask=exp(-dot(p,p)*3.0)*wisps*0.20*life;
        return vec4<f32>(vec3<f32>(0.72,0.79,0.82),mask);
    }
    let n=normalize(in.world_normal);
    let plane=mix(in.world_position.xy,in.world_position.xz,abs(n.y));
    let p=floor(plane/2.0);
    let warp=vec2<f32>(sin(p.y*0.13+t*0.7),cos(p.x*0.11-t*0.5))*2.0;
    let q=p+warp;
    let flow=sin(q.x*0.16+t*0.8)*cos(q.y*0.19+t*1.5)+sin((q.x+q.y)*0.12-t*0.5);
    let shade=clamp(flow*0.24+0.5,0.0,1.0);
    let face=0.72+0.18*max(n.z,0.0)+0.20*max(n.y,0.0);
    if effect.w > 0.5 {
        let lava = effect.y > 0.5;
        // World-space flow crosses cell boundaries. Vary the length and phase
        // of each stroke along broad streamlines instead of tiling one stamp.
        let surface = select(in.world_position.xy, in.world_position.zy, abs(n.x)>0.5);
        let sheet = select(surface, in.world_position.xz, abs(n.y)>0.5);
        let u = sheet.x;
        let v = sheet.y;
        let ribbon = sin(u*0.047 - t*1.35 + sin(v*0.069+t*0.36))*1.6
                   + sin(u*0.017 + v*0.042-t*0.77)*2.1;
        if lava {
            let drift = u*0.079+v*0.063-t*0.44+sin(v*0.073+t*0.30)*0.95;
            let seam = abs(sin(drift + 0.85*sin(u*0.051-v*0.078+t*0.39)));
            let width = max(fwidth(seam),0.025);
            let molten = 1.0-smoothstep(0.04,0.12+width,seam);
            let crust = mix(vec3<f32>(0.13,0.020,0.022),vec3<f32>(0.56,0.087,0.020),smoothstep(0.18,0.85,shade));
            let gaps = smoothstep(-0.45,0.52,sin(u*0.18+v*0.11-t*0.67)+0.50*sin(v*0.09-t*0.4));
            let bubbles = floating_type(vec2<f32>(u * 0.069 + 0.17*sin(v*0.05+t*0.39),v*0.083-t*0.18)*effect.w,true,0.42+0.54*(1.0-seam));
            let sparks = smoothstep(0.83,0.99,sin(v*0.22+u*0.06-t*0.91))*smoothstep(0.64,0.99,sin(drift*2.7));
            return vec4<f32>((crust+vec3<f32>(1.47,0.52,0.085)*molten*(0.10+0.29*gaps)+vec3<f32>(0.20,0.065,0.014)*sparks+vec3<f32>(1.38,0.61,0.12)*bubbles*(0.55+0.45*gaps))*face,1.);
        }
        let across = v*0.59 + ribbon;
        let wave = abs(sin(across));
        let feather = max(0.055,fwidth(wave));
        let line = 1.0 - smoothstep(0.07,0.17+feather,wave);
        let broken = smoothstep(-0.15,0.62,sin(u*0.14-t*1.89+sin(across*0.72))+0.52*sin(u*0.059+v*0.13-t*0.63));
        let deep = mix(vec3<f32>(0.008,0.049,0.090),vec3<f32>(0.032,0.22,0.29),shade);
        let fleck = floating_type(vec2<f32>(u*0.068-t*0.41,v*0.098+ribbon*0.12)*effect.w,false,0.40+0.37*broken);
        let highlights = line*broken*(0.12+0.40*shade) + fleck*(0.53+0.43*shade);
        return vec4<f32>((deep+vec3<f32>(0.27,0.64,0.70)*highlights)*face,effect.z*(0.83+0.17*highlights));
    }
    if effect.y>0.5 {
        let veins=pow(max(0.0,1.0-abs(flow)*2.8),3.0);
        let bubbles=pow(max(0.0,sin(q.x*0.31+q.y*0.15+t*1.8)),18.0)*pow(shade,4.0);
        let crust=mix(vec3<f32>(0.12,0.025,0.018),vec3<f32>(0.95,0.19,0.012),shade);
        return vec4<f32>((crust+vec3<f32>(0.65,0.40,0.08)*veins+vec3<f32>(0.45,0.27,0.05)*bubbles)*face*2.2,1.0);
    }
    let caustic=pow(max(0.0,1.0-abs(flow)*3.0),6.0)*0.13;
    let surface=max(n.y,0.0)*(0.05+0.10*sin(p.x*0.25+t*2.0)*sin(p.y*0.23-t));
    return vec4<f32>((mix(vec3<f32>(0.025,0.12,0.22),vec3<f32>(0.10,0.34,0.47),shade)+vec3<f32>(caustic+surface))*face,effect.z);
}
