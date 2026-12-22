#version 330
// Few colours, with a dot pattern to fake the ones in between.
in vec2 fragTexCoord;
uniform sampler2D texture0;
uniform vec2 size;
uniform float step_;
uniform float lines;
uniform vec4 edge;
uniform float time;
out vec4 result;
const float B[16] = float[16](0.,8.,2.,10.,12.,4.,14.,6.,3.,11.,1.,9.,15.,7.,13.,5.);
void main() {
    vec2 p = floor(fragTexCoord * size);
    vec3 c = texelFetch(texture0, ivec2(p), 0).rgb;
    vec2 v = (p + 0.5) / size * 2.0 - 1.0;
    float r = length(v);
    if (lines > 0.0) {
        float a = atan(v.y, v.x * size.x / size.y);
        float k = floor(a * 28.0);
        float n = fract(sin(k * 91.7 + floor(time * 24.0) * 13.1) * 43758.5);
        float on = step(0.82, n) * smoothstep(0.72 + n * 0.3, 1.25, r);
        c += vec3(0.9, 0.86, 1.0) * on * lines;
    }
    c = mix(c, edge.rgb, edge.a * smoothstep(0.55, 1.35, r));
    if (step_ > 1.0) {
        int i = (int(p.y) & 3) * 4 + (int(p.x) & 3);
        float d = (B[i] / 16.0 - 0.47) * step_ * 1.06;
        c = floor((clamp(c * 255.0 + d, 0.0, 255.0)) / step_ + 0.5) * step_ / 255.0;
    }
    result = vec4(c, 1.0);
}
