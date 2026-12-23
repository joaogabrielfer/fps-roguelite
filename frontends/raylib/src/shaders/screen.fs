#version 330
// The small picture on your screen.
in vec2 fragTexCoord;
uniform sampler2D texture0;
uniform vec2 size;
uniform vec2 scale;
uniform float screen;         // 0 plain, 1 an old television, 2 a worn tape
uniform float time;
out vec4 result;

float hash(vec2 p) {
    vec3 q = fract(vec3(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
// The window is rarely a whole number of times larger. Blending only where two dots meet keeps them all
// the same size, so nothing crawls when you move.
vec3 dots(vec2 uv, float soft) {
    vec2 q = uv * size - 0.5;
    vec2 p = floor(q);
    vec2 k = mix(scale, vec2(1.0), soft);
    vec2 f = clamp((q - p - 0.5) * k + 0.5, 0.0, 1.0);
    return texture(texture0, (p + 0.5 + f) / size).rgb;
}
void main() {
    vec2 uv = fragTexCoord;
    if (screen == 1.0) {
        vec2 v = uv * 2.0 - 1.0;
        v *= 1.0 + dot(v.yx * v.yx, vec2(0.016, 0.022));
        uv = v * 0.5 + 0.5;
        if (abs(v.x) > 1.0 || abs(v.y) > 1.0) { result = vec4(0.012, 0.01, 0.018, 1.0); return; }
        vec3 c = dots(uv, 0.6);
        c += dots(uv + vec2(1.2 / size.x, 0.0), 1.0) * vec3(0.10, 0.02, 0.0) + dots(uv - vec2(1.2 / size.x, 0.0), 1.0) * vec3(0.0, 0.02, 0.10);
        // Lines, thinner where it's bright, and three colours side by side.
        float l = dot(c, vec3(0.299, 0.587, 0.114));
        float y = abs(fract(uv.y * size.y) - 0.5) * 2.0;
        c *= 1.0 - (0.50 - 0.34 * l) * y * y;
        int m = int(gl_FragCoord.x / max(floor(scale.x * 0.5), 1.0)) % 3;
        c *= mix(vec3(1.0), m == 0 ? vec3(1.25, 0.86, 0.86) : m == 1 ? vec3(0.86, 1.25, 0.86) : vec3(0.86, 0.86, 1.25), 0.55);
        float rim = smoothstep(1.0, 0.965, abs(v.x)) * smoothstep(1.0, 0.95, abs(v.y));
        result = vec4(c * 1.18 * rim, 1.0);
        return;
    }
    if (screen == 2.0) {
        float row = floor(uv.y * size.y);
        // Colour comes late and smeared, brightness doesn't. Tapes did that.
        vec3 c = dots(uv, 0.7);
        float l = dot(c, vec3(0.299, 0.587, 0.114));
        vec3 smear = vec3(0.0);
        for (int i = 0; i < 7; i++) smear += dots(uv - vec2((float(i) * 1.3 - 1.0) / size.x, 0.0), 1.0) / 7.0;
        smear = max(smear, 0.0);
        c = smear + (l - dot(smear, vec3(0.299, 0.587, 0.114)));
        c = mix(c, c * vec3(1.05, 0.98, 1.04) + 0.02, 1.0);
        // A little snow, and the torn line at the bottom.
        float s = hash(vec2(floor(uv.x * size.x / 5.0), row) + floor(time * 20.0) * 7.0);
        c += step(0.9993, s) * 0.5;
        float band = smoothstep(0.035, 0.0, uv.y);
        c = mix(c, vec3(hash(vec2(floor(uv.x * size.x / 3.0), row + floor(time * 24.0) * 3.0))) * 0.6, band * 0.7);
        c *= 0.95 + 0.05 * sin(uv.y * size.y * 3.14159);
        result = vec4(c, 1.0);
        return;
    }
    result = vec4(dots(uv, 0.0), 1.0);
}
