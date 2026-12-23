#version 330
// Water on the ground: how dark it makes the stones, and what it mirrors. Worked out from the finished large picture
// and its depth, so it needs nothing from the map. The colour is what is added, and alpha is what is left of the ground.
in vec2 fragTexCoord;
uniform sampler2D texture0;
uniform sampler2D depth;
uniform vec2 size;
uniform float slope;          // half the view, top to bottom, as a slope
uniform vec3 eye;
uniform vec3 ahead;
uniform vec3 right;
uniform vec3 up;
uniform vec2 water;           // how wet all of it is, and how much of it lies in puddles
uniform vec2 mirror;          // how strong, and how broken up
uniform float rain;
uniform vec3 skyTop;
uniform vec3 skyMid;
uniform vec3 skyLow;
uniform vec3 moonFrom;
uniform float fogFar;
uniform float time;
out vec4 result;

const float B[16] = float[16](0.,8.,2.,10.,12.,4.,14.,6.,3.,11.,1.,9.,15.,7.,13.,5.);
float hash(vec2 p) {
    vec3 q = fract(vec3(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
float cloud(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}
// One divided by the distance ahead, as in print.fs.
float nearness(vec2 uv, out bool hand) {
    float d = texture(depth, uv).r;
    hand = d < 0.02;
    float n = 0.1, f = 400.0, z = (max(d, 0.02) - 0.02) / 0.98;
    return (f + n - (z * 2.0 - 1.0) * (f - n)) / (2.0 * n * f);
}
vec3 sky(vec3 d) {
    float h = clamp(d.y, 0.0, 1.0);
    vec3 c = mix(skyLow, skyMid, smoothstep(0.0, 0.26, h));
    c = mix(c, skyTop, smoothstep(0.12, 0.75, h));
    float m = max(dot(d, moonFrom), 0.0);
    return c + vec3(0.30, 0.22, 0.30) * pow(m, 14.0) * 0.5 + vec3(0.50, 0.44, 0.32) * smoothstep(0.9975, 0.9985, m);
}
// Clouds in a storm. They lie on a flat ceiling, drift, and have few steps of brightness like everything else.
uniform vec4 storm;           // how much of the sky they cover, water on the walls, lightning, time
uniform vec2 boltFrom;        // where the lightning is
float lump(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    vec4 h = fract(sin(vec4(dot(i, vec2(127.1, 311.7)), dot(i + vec2(1, 0), vec2(127.1, 311.7)), dot(i + vec2(0, 1), vec2(127.1, 311.7)), dot(i + vec2(1, 1), vec2(127.1, 311.7)))) * 43758.5453);
    return mix(mix(h.x, h.y, f.x), mix(h.z, h.w, f.x), f.y);
}
vec3 clouds(vec3 d, vec3 c) {
    if (storm.x <= 0.01 || d.y < 0.0) return c;
    vec2 p = d.xz / (d.y + 0.16) * 1.15 + storm.w * vec2(0.022, -0.013);
    float n = lump(p) * 0.5 + lump(p * 2.3 + 7.0) * 0.3 + lump(p * 5.1 + 19.0) * 0.2;
    // The ones in front of the moon are always thick.
    float m = max(dot(d, moonFrom), 0.0);
    float there = smoothstep(0.62 - storm.x * 0.42, 0.74 - storm.x * 0.34, n + pow(m, 40.0) * 0.16 * storm.x);
    float lit = floor(n * 9.0) / 9.0;
    vec3 body = mix(skyMid * 0.42, skyLow * 0.80, lit) + vec3(0.42, 0.34, 0.36) * pow(m, 26.0) * (0.75 - lit) * 0.8;
    vec2 way = normalize(d.xz + vec2(1e-5));
    float bolt = storm.z * smoothstep(0.35, 1.0, dot(way, boltFrom)) * (1.0 - smoothstep(0.05, 0.75, d.y));
    body += vec3(0.44, 0.42, 0.62) * bolt * (0.35 + 0.9 * lit);
    return mix(c + vec3(0.20, 0.19, 0.30) * bolt, body, there * min(storm.x * 1.6, 1.0));
}
vec2 aspect() { return vec2(slope * size.x / size.y, slope); }
vec3 ray(vec2 uv) {
    vec2 v = (uv * 2.0 - 1.0) * aspect();
    return ahead + right * v.x + up * v.y;
}
// Where a place is in the picture, and how far ahead.
vec3 seen(vec3 p) {
    vec3 d = p - eye;
    float z = dot(d, ahead);
    return vec3(vec2(dot(d, right), dot(d, up)) / (max(z, 0.01) * aspect()) * 0.5 + 0.5, z);
}
// Rings where drops fall, as a slope.
vec2 rings(vec2 p) {
    vec2 all = vec2(0.0);
    for (int k = 0; k < 2; k++) {
        vec2 q = p * (1.5 + float(k) * 0.9) + float(k) * 17.3;
        vec2 i = floor(q);
        float t = time * 1.3 + hash(i + 3.1) * 9.0;
        float n = floor(t), a = fract(t);
        if (hash(i + n * 7.7) > 0.25 + rain * 0.6) continue;
        vec2 c = q - i - 0.3 - 0.4 * vec2(hash(i + n), hash(i + n + 5.0));
        float r = length(c);
        float w = sin((r - a * 0.34) * 62.0) * smoothstep(0.06, 0.0, abs(r - a * 0.30)) * (1.0 - a) * smoothstep(0.5, 0.36, r);
        all += c / max(r, 0.01) * w;
    }
    return all;
}
void main() {
    vec2 uv = fragTexCoord;
    ivec2 dot_ = ivec2(uv * size);
    result = vec4(0.0, 0.0, 0.0, 1.0);
    bool hand, h;
    float w = nearness(uv, hand);
    if (hand || w < 1.0 / 110.0) return;

    // One divided by the distance is flat across a flat surface, so how it changes says which way the surface looks.
    vec2 one = 2.0 / size;
    float l = w - nearness(uv - vec2(one.x, 0.0), h), r = nearness(uv + vec2(one.x, 0.0), h) - w;
    float d = w - nearness(uv - vec2(0.0, one.y), h), u = nearness(uv + vec2(0.0, one.y), h) - w;
    vec2 to = aspect() * 2.0 * one;
    float dx = (abs(l) < abs(r) ? l : r) / to.x, dy = (abs(d) < abs(u) ? d : u) / to.y;
    vec2 v = (uv * 2.0 - 1.0) * aspect();
    vec3 n = normalize(ahead * (w - v.x * dx - v.y * dy) + right * dx + up * dy);
    vec3 way = ray(uv);
    if (dot(n, way) > 0.0) n = -n;
    float level = smoothstep(0.80, 0.93, n.y);
    if (level <= 0.0) return;

    float far = 1.0 / w;
    vec3 at = eye + way * far;
    // Puddles lie where the ground is low, and that is always in the same places.
    float low = cloud(at.xz * 0.21) * 0.55 + cloud(at.xz * 0.63 + 9.0) * 0.30 + cloud(at.xz * 2.3 + 31.0) * 0.15;
    float edge = 1.0 - water.y;
    float pool = water.y > 0.0 ? smoothstep(edge * 0.72 + 0.115, edge * 0.72 + 0.165, low) : 0.0;
    float damp = water.x * (0.55 + 0.45 * cloud(at.xz * 1.1 + 4.0));
    float wet = max(damp, pool) * level;
    if (wet <= 0.01) return;

    float spread = (B[(dot_.y & 3) * 4 + (dot_.x & 3)] + 0.5) / 16.0;
    float near = exp(-far / 26.0);
    vec2 stir = (vec2(cloud(at.xz * 3.1 + time * 0.5), cloud(at.xz * 3.1 - time * 0.45 + 40.0)) - 0.5) * 0.016;
    if (rain > 0.0) stir += rings(at.xz) * 0.10 * near * pool;
    // The stones between puddles are only shiny, so they smear what they show.
    float rough = mix(0.16, 0.012, pool) * mirror.y;
    vec3 look = normalize(way);
    vec3 sum = vec3(0.0);
    // Far away one look is enough.
    int takes = far < 30.0 ? 2 : 1;
    vec2 bumps = (vec2(cloud(at.xz * 9.0), cloud(at.xz * 9.0 + 70.0)) - 0.5) * rough * 0.9;
    for (int k = 0; k < takes; k++) {
        vec2 q = vec2(hash(vec2(dot_) + float(k) * 13.7), hash(vec2(dot_.yx) + float(k) * 29.1 + 7.0)) - 0.5;
        vec3 m = normalize(vec3(stir.x + bumps.x + q.x * rough * 0.3, 1.0, stir.y + bumps.y + q.y * rough * 0.3));
        vec3 go = reflect(look, m);
        go.y = max(go.y, 0.01);
        vec3 back = clouds(normalize(go), sky(normalize(go)));
        float t = 0.12 + 0.10 * spread, was = 0.0;
        for (int i = 0; i < 18; i++) {
            vec3 s = seen(at + go * t);
            if (s.z < 0.1 || s.x < 0.0 || s.x > 1.0 || s.y < 0.0 || s.y > 1.0) break;
            float there = 1.0 / nearness(s.xy, h);
            if (!h && s.z > there && s.z - there < 0.35 + (t - was) * 1.6 && there < 300.0) {
                float a = was, b = t;
                for (int j = 0; j < 6; j++) {
                    float mid = (a + b) * 0.5;
                    s = seen(at + go * mid);
                    if (s.z > 1.0 / nearness(s.xy, h)) b = mid; else a = mid;
                }
                vec2 rim = smoothstep(vec2(0.0), vec2(0.10, 0.06), s.xy) * smoothstep(vec2(1.0), vec2(0.90, 0.94), s.xy);
                vec3 c = texture(texture0, s.xy).rgb;
                back = mix(back * 0.45, c, rim.x * rim.y);
                break;
            }
            was = t;
            t *= 1.48;
        }
        // Lamps and windows burn through.
        float b = dot(back, vec3(0.299, 0.587, 0.114));
        // But not as single bright dots where it's only damp.
        sum += min(back * (1.0 + 0.55 * smoothstep(0.45, 0.9, b)), vec3(mix(0.5, 2.0, pool)));
    }
    sum /= float(takes);
    float flat_ = 1.0 - clamp(-look.y, 0.0, 1.0);
    float shows = mix(0.10, 0.22, pool) + mix(0.45, 0.78, pool) * pow(flat_, 2.6);
    shows *= mirror.x * wet;
    float mist = exp(-pow(far / fogFar, 2.0) * 1.4) * smoothstep(110.0, 70.0, far);
    // A thin dark rim where a puddle begins.
    float rim = pool * (1.0 - pool) * 4.0;
    float dark = wet * mix(0.34, 0.58, pool) + rim * 0.12;
    result = vec4(sum * clamp(shows, 0.0, 0.95) * mist, 1.0 - clamp(dark + shows * 0.25, 0.0, 0.9) * mist);
}
