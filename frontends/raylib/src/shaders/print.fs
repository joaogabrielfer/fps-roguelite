#version 330
// Turns the large picture into the small one, dot by dot. Every effect here is an option in data/picture.toml.
in vec2 fragTexCoord;
uniform sampler2D texture0;
uniform sampler2D depth;
uniform sampler2D halo;
uniform sampler2D pool;       // what wet ground adds, and what is left of it
uniform float wet;
uniform float dust;
uniform vec2 size;
uniform float slope;          // half the view, top to bottom, as a slope
uniform float corners;
uniform vec2 ink;             // strength, and how many dots thick
uniform float glow;
uniform float contrast;
uniform float saturation;
uniform vec3 wash;
uniform vec2 film;            // grain, and dark uneven edges
uniform float steps;          // coarse brightness
uniform float levels;         // steps of red, green and blue
uniform float colours;        // use the palette below
uniform vec3 palette[32];
uniform float dither;
uniform float lines;
uniform vec4 edge;
uniform float time;
uniform vec2 hush;            // out of focus, and how bright it still is
out vec4 result;

const float B[16] = float[16](0.,8.,2.,10.,12.,4.,14.,6.,3.,11.,1.,9.,15.,7.,13.,5.);
float bayer(ivec2 p) { return (B[(p.y & 3) * 4 + (p.x & 3)] + 0.5) / 16.0; }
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
// One divided by the distance. Flat things are straight lines in it, so bends are easy to find.
float nearness(vec2 uv, out bool hand) {
    float d = texture(depth, uv).r;
    hand = d < 0.02;
    float n = hand ? 0.004 : 0.1, f = hand ? 40.0 : 400.0;
    float z = hand ? d / 0.02 : (d - 0.02) / 0.98;
    float far = 2.0 * n * f / (f + n - (z * 2.0 - 1.0) * (f - n));
    return 1.0 / (hand ? far / 0.08 : far);
}
void main() {
    vec2 uv = fragTexCoord;
    ivec2 dot_ = ivec2(uv * size);
    vec3 c = texture(texture0, uv).rgb;
    vec2 one = 1.0 / size;
    float spread = bayer(dot_);

    if (hush.x > 0.0) {
        // Smaller copies of the picture, looked at from around each dot.
        vec3 sum = vec3(0.0);
        for (int i = 0; i < 16; i++) {
            float a = float(i) * 2.39996, r = sqrt((float(i) + 0.5) / 16.0) * 15.0 * size.y / 540.0;
            sum += min(textureLod(texture0, uv + vec2(cos(a), sin(a)) * r * one, 3.0).rgb, 2.0);
        }
        c = mix(c, sum / 16.0, hush.x);
    } else if (corners > 0.0 || ink.x > 0.0) {
        bool hand, h;
        float w = nearness(uv, hand);
        float far = 1.0 / w;
        if (far < 120.0) {
            float fade = exp(-far / 45.0);
            if (corners > 0.0 && !hand) {
                float sum = 0.0;
                float r0 = clamp(0.55 * w / slope * size.y * 0.5, 2.0, 46.0);
                for (int i = 0; i < 6; i++) {
                    float a = (float(i) + spread) * 0.5236 * 1.0;
                    float r = r0 * (0.25 + 0.75 * fract(float(i) * 0.618 + spread));
                    vec2 o = vec2(cos(a), sin(a)) * r * one;
                    float p = nearness(uv + o, h);
                    if (h) p = w;
                    float q = nearness(uv - o, h);
                    if (h) q = w;
                    // Something much closer is another thing, not a corner.
                    float reach = 0.9 * w * w;
                    float bend = (min(p, w + reach) + min(q, w + reach)) * 0.5 - w;
                    if (p > w + reach * 1.6 || q > w + reach * 1.6) bend *= 0.35;
                    sum += clamp(bend / (w * w * 0.16) - 0.08, 0.0, 1.0);
                }
                c *= 1.0 - corners * sum / 6.0 * fade;
            }
            if (ink.x > 0.0) {
                vec2 o = one * ink.y;
                float a = nearness(uv + vec2(o.x, 0.0), h) + nearness(uv - vec2(o.x, 0.0), h);
                float b = nearness(uv + vec2(0.0, o.y), h) + nearness(uv - vec2(0.0, o.y), h);
                float bend = max(w - a * 0.5, w - b * 0.5) / w;
                float k = smoothstep(0.012, 0.045, bend) * ink.x * fade;
                c = mix(c, c * vec3(0.12, 0.08, 0.14), k);
            }
        }
    }
    if (wet > 0.5) {
        vec4 p = texture(pool, uv);
        c = mix(c * p.a + p.rgb, c, hush.x);
    }
    if (glow > 0.0) {
        vec3 g = texture(halo, uv).rgb * glow;
        c = 1.0 - (1.0 - min(c, 1.0)) * (1.0 - min(g, 1.0));
    }

    vec2 v = uv * 2.0 - 1.0;
    float r = length(v);
    if (lines > 0.0) {
        float a = atan(v.y, v.x * size.x / size.y);
        float k = floor(a * 28.0);
        float n = fract(sin(k * 91.7 + floor(time * 24.0) * 13.1) * 43758.5);
        float on = step(0.82, n) * smoothstep(0.72 + n * 0.3, 1.25, r);
        c += vec3(0.9, 0.86, 1.0) * on * lines;
    }

    float l = dot(c, vec3(0.299, 0.587, 0.114));
    c = max(mix(vec3(l), c, saturation), 0.0);
    c = pow(c, vec3(contrast)) * wash * (1.0 + (contrast - 1.0) * 0.55);
    if (film.y > 0.0) {
        float torn = cloud(uv * vec2(9.0, 6.0)) * 0.35 + cloud(uv * vec2(31.0, 22.0)) * 0.15;
        c *= 1.0 - film.y * smoothstep(0.55, 1.45, r + torn - 0.2);
    }
    if (film.x > 0.0) {
        float n = hash(vec2(dot_) + floor(time * 14.0) * vec2(37.0, 91.0)) - 0.5;
        c += n * film.x * (0.05 + 0.10 * (1.0 - l)) + n * film.x * 0.25 * l;
    }
    if (dust > 0.0) {
        // Stains that stay where they are, like on glass nobody ever cleaned. Lights shine through them.
        vec2 q = uv * vec2(size.x / size.y, 1.0);
        float s = cloud(q * 3.1 + 5.0) * 0.5 + cloud(q * 8.7 + 1.0) * 0.3 + cloud(q * 27.0) * 0.2;
        float stain = smoothstep(0.52, 0.74, s) * (0.25 + 0.75 * smoothstep(0.3, 1.1, r));
        c = mix(c, c * vec3(0.56, 0.48, 0.40) + texture(halo, uv).rgb * 0.16, stain * min(dust, 1.0) * 0.75);
        // Specks and hairs, a few new ones now and then.
        float shot = floor(time * 7.0);
        vec2 i = floor(q * 13.0);
        vec2 f = fract(q * 13.0) - 0.5;
        float there = step(1.0 - 0.018 * dust, hash(i + shot * 3.7));
        vec2 o = vec2(hash(i + shot), hash(i + shot + 9.0)) - 0.5;
        float a = hash(i + 2.0) * 6.28;
        f = mat2(cos(a), sin(a), -sin(a), cos(a)) * (f - o * 0.6);
        float speck = smoothstep(0.075, 0.045, length(f * vec2(1.0, 1.0 + 6.0 * step(0.7, hash(i + 4.0)))));
        c = mix(c, hash(i + shot + 1.0) < 0.6 ? c * 0.25 : c + 0.35, there * speck * 0.8);
        // Two scratches that wander from top to bottom.
        for (int k = 0; k < 2; k++) {
            float t = floor(time * 0.7 + float(k) * 0.5);
            float x = hash(vec2(t, float(k) + 2.0)) + (cloud(vec2(uv.y * 2.0, t)) - 0.5) * 0.006;
            float on = step(0.45, hash(vec2(t, float(k) + 8.0))) * step(0.35, cloud(vec2(uv.y * 5.0 + t, float(k))));
            c += on * min(dust, 1.2) * 0.13 * smoothstep(1.2 / size.x, 0.0, abs(uv.x - x));
        }
    }
    c = mix(c, edge.rgb, edge.a * smoothstep(0.55, 1.35, r));
    if (hush.y < 1.0) c = mix(vec3(dot(c, vec3(0.3, 0.55, 0.15))) * vec3(1.0, 0.86, 1.02), c, 0.45 + 0.55 * hush.y) * hush.y;
    c = clamp(c, 0.0, 1.0);

    float d = 0.0;
    if (dither == 1.0) d = spread - 0.5;
    else if (dither == 2.0) d = bayer(dot_ >> 1) - 0.5;
    else if (dither == 3.0) d = fract(52.9829189 * fract(dot(vec2(dot_), vec2(0.06711056, 0.00583715)))) - 0.5;
    else if (dither == 4.0) d = abs(fract(float(dot_.x + dot_.y) / 5.0) - 0.5) * 2.0 - 0.6;
    if (colours > 0.5) {
        vec3 t = c + d * 0.13;
        float best = 1e9;
        vec3 pick = c;
        for (int i = 0; i < 32; i++) {
            vec3 q = palette[i] - t;
            float k = dot(q * q, vec3(0.30, 0.50, 0.20));
            if (k < best) { best = k; pick = palette[i]; }
        }
        c = pick;
    } else if (levels > 1.0) {
        // Darker steps are smaller, or the night would be one black hole.
        vec3 q = sqrt(c) * levels;
        c = floor(q + d + 0.5) / levels;
        c *= c;
    } else if (steps > 1.0) {
        // Only brightness comes in steps, so shadows keep their colour.
        float b = max(dot(c, vec3(0.299, 0.587, 0.114)) * 255.0, 0.5);
        c *= max(floor((b + d * steps) / steps + 0.5) * steps, steps * 0.3) / b;
    }
    result = vec4(c, 1.0);
}
