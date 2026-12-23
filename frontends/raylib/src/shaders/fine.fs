#version 330
// A mask or a part on its own. What the light does to its colours was worked out by tools/models/fine.py.
// Here is what changes when it turns: varnish, metal, and the marks of the brush under them.
in vec3 at;
in vec3 local;
in vec3 normal;
in vec4 color;
in float metal;
uniform vec3 eye;
uniform float time;
uniform float flash;
uniform float dark;     // 1 is as it is, 0 black
uniform vec4 spot;      // the box of one place on a weapon, in its own measure
uniform float lit;      // how much that lights up
uniform vec4 rest;      // what everything else becomes, and how much
out vec4 result;

float hash(vec3 p) {
    p = fract(p * 0.3183099 + vec3(0.71, 0.113, 0.419));
    p *= 17.0;
    return fract(p.x * p.y * p.z * (p.x + p.y + p.z));
}
float noise(vec3 x) {
    vec3 i = floor(x), f = fract(x);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(mix(hash(i), hash(i + vec3(1, 0, 0)), f.x), mix(hash(i + vec3(0, 1, 0)), hash(i + vec3(1, 1, 0)), f.x), f.y),
               mix(mix(hash(i + vec3(0, 0, 1)), hash(i + vec3(1, 0, 1)), f.x), mix(hash(i + vec3(0, 1, 1)), hash(i + vec3(1, 1, 1)), f.x), f.y), f.z);
}
// How far it is to the nearest crack in the varnish.
float cracks(vec3 x) {
    vec3 i = floor(x), f = fract(x);
    float a = 9.0, b = 9.0;
    for (int n = 0; n < 27; n++) {
        vec3 o = vec3(n % 3, (n / 3) % 3, n / 9) - 1.0;
        vec3 c = o + vec3(hash(i + o), hash(i + o + 31.7), hash(i + o + 77.3)) - f;
        float d = dot(c, c);
        if (d < a) { b = a; a = d; } else if (d < b) b = d;
    }
    return sqrt(b) - sqrt(a);
}
// What stands around it: a dark blue night, a row of lit windows, and a warm floor.
vec3 around(vec3 r) {
    vec3 c = mix(vec3(0.07, 0.05, 0.08), vec3(0.17, 0.16, 0.25), smoothstep(-0.2, 0.9, r.y));
    c = mix(c, vec3(0.34, 0.13, 0.05), smoothstep(0.05, -0.8, r.y));
    float side = atan(r.x, -r.z);
    float window = smoothstep(0.55, 0.75, sin(side * 5.0 + 0.6)) * smoothstep(0.10, 0.18, r.y) * smoothstep(0.62, 0.52, r.y);
    c += vec3(1.9, 1.15, 0.45) * window;
    c += vec3(0.5, 0.65, 1.3) * smoothstep(0.93, 0.99, dot(r, normalize(vec3(-0.75, 0.55, -0.35))));
    return c;
}
float shine(vec3 n, vec3 v, vec3 l, float rough) {
    vec3 h = normalize(l + v);
    float a = rough * rough, a2 = a * a;
    float d = max(dot(n, h), 0.0);
    float k = d * d * (a2 - 1.0) + 1.0;
    float s = a2 / (3.14159 * k * k);
    float nl = max(dot(n, l), 0.0), nv = max(dot(n, v), 0.02);
    return s * nl / (4.0 * mix(nl, 1.0, 0.5) * mix(nv, 1.0, 0.5));
}
void main() {
    vec3 n = normalize(normal), v = normalize(eye - at);
    if (dot(n, v) < -0.15) n = -n;
    // Brush strokes go around, dents go anywhere.
    float high = noise(local * vec3(11.0, 25.0, 11.0) + 3.0 * noise(local * 4.0)) * 0.3 + noise(local * 13.0) * 0.7 + noise(local * 47.0) * 0.16;
    vec3 px = dFdx(at), py = dFdy(at);
    float hx = dFdx(high), hy = dFdy(high);
    vec3 r1 = cross(py, n), r2 = cross(n, px);
    float det = dot(px, r1);
    n = normalize(n - (r1 * hx + r2 * hy) * sign(det) / max(abs(det), 1e-7) * mix(0.013, 0.007, metal));

    vec3 base = pow(color.rgb, vec3(2.2)) * 2.0;
    float gloss = color.a;
    float patchy = smoothstep(0.35, 0.65, noise(local * 2.3 + 4.0));
    float line = smoothstep(0.055, 0.0, cracks(local * 7.0)) * patchy * (1.0 - metal);
    base *= 1.0 - 0.55 * line;
    gloss *= 1.0 - 0.6 * line;
    base *= 0.90 + 0.20 * noise(local * vec3(16.0, 44.0, 16.0) + 5.0 * noise(local * 5.0));

    float rough = mix(0.62, 0.20, gloss);
    float bright = max(max(base.r, base.g), max(base.b, 0.04));
    // Dark steel doesn't shine like brass.
    vec3 f0 = mix(vec3(0.045), base / bright * 0.85 * clamp(0.16 + bright * 1.6, 0.0, 1.0), metal);
    float edge = pow(1.0 - max(dot(n, v), 0.0), 5.0);
    vec3 f = f0 + (1.0 - f0) * edge * gloss * 0.8;
    float flicker = 1.0 + 0.10 * sin(time * 9.0) + 0.07 * sin(time * 14.7);
    vec3 s = vec3(3.4, 2.75, 2.0) * shine(n, v, normalize(vec3(1.1, 1.5, -1.7)), rough);
    s += vec3(1.1, 1.4, 2.2) * mix(1.0, 0.45, metal) * shine(n, v, normalize(vec3(-2.0, 0.7, -0.3)), rough);
    s += vec3(2.0, 0.85, 0.28) * flicker * shine(n, v, normalize(vec3(-0.35, -1.5, -1.3)), rough);
    vec3 c = base * mix(1.0, 0.42, metal) + f * (s * 2.6 + around(reflect(-v, n)) * mix(0.55, 1.15, metal) * mix(0.35, 1.0, gloss));
    // The moon finds every edge.
    c += vec3(0.20, 0.26, 0.55) * (1.0 - 0.6 * metal) * pow(1.0 - max(dot(n, v), 0.0), 3.0) * smoothstep(0.1, -0.7, n.x) * 0.8;
    // Steel is grey, whatever the night around it says.
    float purple = max(min(c.r, c.b) - c.g, 0.0) * metal;
    c -= vec3(purple, -purple * 0.35, purple) * 0.8;
    c *= 1.12;
    c = c * (2.51 * c + 0.03) / (c * (2.43 * c + 0.59) + 0.14);
    c = pow(clamp(c, 0.0, 1.0), vec3(1.0 / 2.2)) * dark;
    if (lit > 0.0 || rest.a > 0.0) {
        vec2 d = max(spot.xy - local.xy, local.xy - spot.zw);
        float in_it = smoothstep(0.004, -0.004, max(d.x, d.y));
        float rim = pow(1.0 - max(dot(n, v), 0.0), 1.6);
        vec3 shown = c * 1.25 + vec3(1.0, 0.68, 0.22) * (0.10 + 0.75 * rim);
        c = mix(mix(c, rest.rgb * (0.82 + 0.35 * dot(c, vec3(0.33))), rest.a), mix(c, shown, lit), in_it);
    }
    result = vec4(mix(c, vec3(1.0, 0.94, 0.76), flash), 1.0);
}
