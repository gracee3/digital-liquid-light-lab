// Analytic thickness-inspired GPU pipeline proof. This is not a fluid solver.
struct Preview { time:f32, impulse:f32, seed:f32, _pad:f32, tilt:vec2<f32>, resolution:vec2<f32> };
@group(0) @binding(0) var<uniform> preview:Preview;

@vertex fn vs_main(@builtin(vertex_index) i:u32)->@builtin(position) vec4<f32>{
 let p=array<vec2<f32>,3>(vec2(-1.0,-1.0),vec2(3.0,-1.0),vec2(-1.0,3.0)); return vec4(p[i],0.0,1.0);
}
@fragment fn fs_main(@builtin(position) position:vec4<f32>)->@location(0) vec4<f32>{
 let uv=position.xy/preview.resolution; let centered=uv*2.0-1.0;
 let wave=sin((centered.x+preview.tilt.x)*9.0+preview.time*1.4+preview.seed*.001)*cos((centered.y+preview.tilt.y)*7.0-preview.time);
 let thickness=smoothstep(1.15,.05,length(centered+preview.tilt*.25)+wave*.08-preview.impulse*.12);
 let violet=vec3(.26,.04,.55); let cyan=vec3(.02,.42,.57); let color=mix(violet,cyan,.5+.5*wave);
 return vec4(color*(.25+thickness*.9)+vec3(preview.impulse*.14),1.0);
}
