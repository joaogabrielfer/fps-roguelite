#version 330
// Painted by hand: flat planes in a few flat steps of light, bare wood where the paint is worn off along the edges.
in vec3 local;
in vec3 normal;
in vec3 near;
flat in vec3 facet;
flat in vec3 edge;
flat in int paint;
in float sky;
uniform float ink;      // 1 for the dark line around it
uniform float print;    // 1 cuts it like a print, in ink on nothing but its own shape
uniform float light;
uniform float dot_size; // pixels
uniform vec2 lamp;
uniform vec3 paper;
out vec4 result;

// What it's painted with, and what comes out from under that. The same order as in tools/models/cuts.py.
const vec3 PAINT[23] = vec3[](
    vec3(0.663, 0.184, 0.165),
    vec3(0.435, 0.102, 0.125),
    vec3(0.122, 0.435, 0.408),
    vec3(0.184, 0.310, 0.525),
    vec3(0.867, 0.624, 0.208),
    vec3(0.910, 0.851, 0.698),
    vec3(0.129, 0.078, 0.110),
    vec3(0.518, 0.333, 0.227),
    vec3(0.765, 0.584, 0.376),
    vec3(0.353, 0.212, 0.149),
    vec3(0.890, 0.827, 0.651),
    vec3(0.663, 0.541, 0.333),
    vec3(0.710, 0.604, 0.408),
    vec3(0.788, 0.722, 0.588),
    vec3(0.561, 0.231, 0.235),
    vec3(0.290, 0.267, 0.314),
    vec3(0.161, 0.137, 0.173),
    vec3(0.827, 0.604, 0.208),
    vec3(0.478, 0.275, 0.188),
    vec3(0.937, 0.886, 0.741),
    vec3(0.682, 0.690, 0.298),
    vec3(0.251, 0.376, 0.235),
    vec3(0.357, 0.376, 0.439)
);
const vec3 UNDER[23] = vec3[](
    vec3(0.780, 0.604, 0.388),
    vec3(0.725, 0.541, 0.345),
    vec3(0.780, 0.604, 0.388),
    vec3(0.780, 0.604, 0.388),
    vec3(0.541, 0.353, 0.188),
    vec3(0.725, 0.541, 0.345),
    vec3(0.427, 0.294, 0.200),
    vec3(0.753, 0.541, 0.337),
    vec3(0.886, 0.741, 0.525),
    vec3(0.604, 0.416, 0.259),
    vec3(0.969, 0.929, 0.812),
    vec3(0.847, 0.753, 0.541),
    vec3(0.863, 0.780, 0.580),
    vec3(0.902, 0.855, 0.733),
    vec3(0.761, 0.416, 0.376),
    vec3(0.655, 0.627, 0.659),
    vec3(0.553, 0.502, 0.471),
    vec3(1.000, 0.890, 0.604),
    vec3(0.718, 0.502, 0.353),
    vec3(1.000, 1.000, 1.000),
    vec3(0.875, 0.878, 0.557),
    vec3(0.498, 0.604, 0.384),
    vec3(0.725, 0.753, 0.800)
);
const int METAL = 23;

float hash(vec3 p) { p = fract(p * 0.3183 + 0.1); p *= 17.0; return fract(p.x * p.y * p.z * (p.x + p.y + p.z)); }
float noise(vec3 x) {
    vec3 i = floor(x), f = fract(x);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(mix(hash(i), hash(i + vec3(1, 0, 0)), f.x), mix(hash(i + vec3(0, 1, 0)), hash(i + vec3(1, 1, 0)), f.x), f.y),
               mix(mix(hash(i + vec3(0, 0, 1)), hash(i + vec3(1, 0, 1)), f.x), mix(hash(i + vec3(0, 1, 1)), hash(i + vec3(1, 1, 1)), f.x), f.y), f.z);
}
float grid(vec2 q) {
    ivec2 i = ivec2(q) & 3;
    int a = i.x ^ i.y, k = ((a & 1) << 3) | ((i.y & 1) << 2) | (a & 2) | ((i.y & 2) >> 1);
    return (float(k) + 0.5) / 16.0;
}

void main() {
    const vec3 INK = vec3(0.085, 0.045, 0.08);
    if (ink > 0.5) {
        result = vec4(INK, 1.0);
        return;
    }
    bool metal = (METAL >> paint & 1) == 1;
    vec3 c = PAINT[paint], under = UNDER[paint];
    float big = noise(local * 7.0), mid = noise(local * 19.0), fine = noise(local * 55.0), grain = noise(local * vec3(60.0, 7.0, 60.0));
    vec3 a = mix(vec3(9.0), near, vec3(equal(edge, vec3(1.0)))), b = mix(vec3(9.0), near, vec3(equal(edge, vec3(2.0))));
    float outer = min(a.x, min(a.y, a.z)), inner = min(b.x, min(b.y, b.z));
    vec3 L = normalize(vec3(-0.45 + lamp.x * 0.5, 0.75 - lamp.y * 0.3, -0.75)), B = normalize(vec3(0.7, -0.35, -0.35));
    float open = mix(0.30, 1.0, sky * sky), t = grid(gl_FragCoord.xy / max(dot_size, 1.0)) - 0.5;
    float lit = max(dot(normal, L), 0.0) * open, back = max(dot(normal, B), 0.0);
    if (print > 0.5) {
        // Light is paper and dark is ink, with lines in between that follow one cut of the knife.
        float l = clamp(lit * 1.10 + 0.10 + back * 0.10, 0.0, 1.0) * mix(0.45, 1.05, smoothstep(0.02, 0.60, dot(c, vec3(0.3, 0.55, 0.15))));
        float at = local.y * 0.80 + local.x * 0.34 + local.z * 0.25 + (big - 0.5) * 0.10;
        float w = abs(fract(at * 17.0) - 0.5) * 2.0;
        float line = step(w, 0.98 - l * 1.55);
        line = max(line, 1.0 - step(0.012, inner));
        line = max(line, (1.0 - step(0.007, outer)) * step(l, 0.45));
        result = vec4(mix(paper, INK, line), 1.0);
        return;
    }
    c *= (0.90 + 0.20 * grain) * (0.93 + 0.14 * hash(floor(facet * 9.0) + 3.0));
    float worn = step(outer, 0.004 + 0.030 * smoothstep(0.35, 0.85, big * 0.6 + mid * 0.4) * (0.4 + fine));
    if (!metal) worn = max(worn, step(0.80, mid * 0.55 + fine * 0.25 + big * 0.28));
    c = mix(c, under * (0.85 + 0.25 * grain), worn * (metal ? 0.75 : 0.92));
    float q = floor(lit * 5.0 + t * 0.9 + 0.5) / 5.0;
    vec3 r = c * (vec3(0.30, 0.20, 0.36) * (0.65 + 0.55 * open) + vec3(1.18, 1.02, 0.82) * q) + c * vec3(0.20, 0.11, 0.26) * back * open;
    if (metal) {
        float s = pow(max(dot(normal, normalize(L + vec3(0.0, 0.0, -1.0))), 0.0), 14.0);
        s = floor(s * 3.0 + t * 0.8 + 0.5) / 3.0;
        r += under * s * 0.55 * open * (0.5 + 0.7 * mid);
        r *= 0.92 + 0.2 * mid;
    }
    float dirt = smoothstep(0.75, 0.1, sky) * (0.35 + 0.65 * big);
    r = mix(r, vec3(0.10, 0.055, 0.085), dirt * 0.62);
    r = mix(r, vec3(0.10, 0.05, 0.08), (1.0 - smoothstep(0.002, 0.010, inner)) * 0.7);
    result = vec4(r * light, 1.0);
}
