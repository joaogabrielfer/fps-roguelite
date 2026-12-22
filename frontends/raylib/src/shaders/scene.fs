#version 330
// kind: 0 plain, 1 with a metre grid, 2 cobbles, 3 glows, 4 sky
in vec3 at;
in vec3 local;
in vec3 normal;
in vec4 color;
flat in float kind;
uniform vec3 eye;
uniform vec3 fogColor;
uniform float fogFar;
uniform float grain;
uniform float flash;
uniform float onBody;
uniform vec3 candle;
uniform float candlePower;
uniform vec4 tint;
out vec4 result;

float noise(vec3 p) {
    p = floor(p);
    return fract(sin(p.x * 12.9 + p.y * 78.2 + p.z * 37.7) * 43758.5);
}
float line(vec2 p, float every, float thick) {
    vec2 q = abs(fract(p / every + 0.5) - 0.5) * every;
    vec2 w = max(fwidth(p), vec2(thick));
    vec2 l = 1.0 - smoothstep(w * 0.5, w, q);
    return max(l.x, l.y) * min(1.0, thick * 3.0 / max(w.x, w.y));
}
void main() {
    vec3 c = color.rgb;
    if (kind > 3.5) { result = vec4(c, 1.0); return; }
    float far = distance(at, eye);
    float fog = 1.0 - exp(-pow(far / fogFar, 2.0));
    if (kind > 2.5) { result = vec4(mix(c, fogColor, fog * 0.6), color.a); return; }

    float l = length(normal);
    vec3 n = l > 0.01 ? normal / l : vec3(0.0, 1.0, 0.0);
    // Things that move carry their texture with them.
    vec3 q = mix(at, local, onBody);
    if (kind > 1.5) {
        vec2 s = q.xz / vec2(0.42, 0.3);
        s.x += mod(floor(s.y), 2.0) * 0.5;
        vec2 f = fract(s);
        float edge = min(min(f.x, 1.0 - f.x), min(f.y, 1.0 - f.y));
        c *= 0.72 + 0.5 * noise(vec3(floor(s), 3.0));
        c *= mix(0.6, 1.0, smoothstep(0.02, 0.14, edge));
    } else if (kind > 0.5) {
        vec3 a = abs(n);
        vec2 p = a.y > 0.6 ? q.xz : (a.x > a.z ? q.zy : q.xy);
        c *= 1.0 - 0.2 * line(p, 1.0, 0.03);
        c *= 1.0 - 0.3 * line(p, 5.0, 0.07);
    }
    // Texture dots smaller than a pixel would only flicker, so they fade out with distance.
    vec3 w = fwidth(q * 9.0);
    float seen = 1.0 - smoothstep(0.7, 2.6, max(w.x, max(w.y, w.z)));
    c *= 1.0 + (noise(q * 9.0 + 0.01) - 0.5) * grain * seen;

    vec3 light = vec3(0.34, 0.30, 0.44)
        + max(dot(n, normalize(vec3(-0.55, 0.75, 0.6))), 0.0) * vec3(0.8, 0.66, 0.5)
        + max(dot(n, normalize(vec3(0.3, 0.35, -1.0))), 0.0) * vec3(0.35, 0.15, 0.1);
    float near = distance(at, candle);
    light += vec3(1.0, 0.72, 0.38) * candlePower * exp(-near * near / 14.0);
    c *= light;
    c = mix(c, vec3(1.0, 0.95, 0.85), flash);
    c = mix(c, tint.rgb, tint.a);
    result = vec4(mix(c, fogColor, fog), color.a);
}
