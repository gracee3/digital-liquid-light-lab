// Procedural diagnostic surface on a kinematic plate. No physical-lighting claim.
struct Plate { mvp:mat4x4<f32>, time_speed:vec4<f32> }; @group(0) @binding(0) var<uniform> plate:Plate;
struct Out { @builtin(position) position:vec4<f32>, @location(0) uv:vec2<f32> };
@vertex fn vs_main(@location(0) position:vec3<f32>,@location(1) uv:vec2<f32>)->Out { var out:Out;out.position=plate.mvp*vec4(position,1.0);out.uv=uv;return out; }
@fragment fn fs_main(in:Out)->@location(0) vec4<f32> { let p=in.uv*2.0-1.0;let wave=sin(p.x*11.0+plate.time_speed.x*1.1)*cos(p.y*8.0-plate.time_speed.x*.7);let violet=vec3(.28,.025,.62);let cyan=vec3(.01,.55,.68);let cell=abs(fract(in.uv*10.0)-.5);let grid=1.0-smoothstep(.455,.49,max(cell.x,cell.y));let glow=min(plate.time_speed.y/8.0,1.0)*.22;return vec4(mix(violet,cyan,.5+.5*wave)*(.72+glow)+grid*.045,1.0); }
