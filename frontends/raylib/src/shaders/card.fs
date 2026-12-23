#version 330
// One layer of a card: its scene, its frame, the picture on top, or a shadow.
in vec2 fragTexCoord;
in vec4 fragColor;
uniform sampler2D texture0;
uniform float layer;    // 0 paper, 1 scene, 2 picture, 3 shadow, 4 something real, as it is,
                        // 5 something real as if it was printed, 6 the back of something, 7 a sticker
uniform float rank;     // 0 Worn, 1 Fine, 2 Royal
uniform float time;
uniform vec2 tilt;
uniform vec3 metal;
uniform float level;    // 1 for a level-up: plain ink on paper, and only the gold shines
uniform float turn;     // radians
uniform float wave;
uniform float flash;
out vec4 result;

const float TAU = 6.2831853;

// A soft band in a few flat steps, like colours printed one after another.
float bands(float x) {
    float b = 0.5 + 0.5 * sin(TAU * x);
    float s = b * 3.0;
    return (floor(s) + smoothstep(0.42, 0.58, fract(s))) / 3.0;
}

void main() {
    vec2 uv = fragTexCoord;
    if (layer == 1.0) {
        vec2 q = (uv - 0.5) / 1.10;
        float a = turn * sin(time * 0.55);
        q = mat2(cos(a), sin(a), -sin(a), cos(a)) * q;
        q += wave * 0.011 * vec2(sin(q.y * 15.0 + time * 2.1), sin(q.x * 13.0 + time * 1.7));
        uv = q + 0.5;
    }
    vec4 t = texture(texture0, uv);
    if (layer == 3.0) {
        result = vec4(fragColor.rgb, 1.0) * t.a * fragColor.a;
        return;
    }
    if (layer == 6.0) {
        result = vec4(t.rgb * fragColor.rgb, t.a) * fragColor.a;
        return;
    }
    if (layer == 7.0) {
        // Flat colours in four steps with a pale rim, like a sticker cut out of a comic.
        float wide = 0.0, inside = 1.0;
        for (int i = 0; i < 12; i++) {
            vec2 d = vec2(cos(float(i) * TAU / 12.0), sin(float(i) * TAU / 12.0));
            inside = min(inside, texture(texture0, uv + d * 0.008).a);
            wide = max(wide, texture(texture0, uv + d * 0.024).a);
        }
        vec3 c = pow(t.rgb / max(t.a, 0.001), vec3(1.05));
        float l = max(max(c.r, c.g), max(c.b, 0.04));
        // Steps with soft edges, so that small eyes and teeth are still there.
        float q = l * 6.0;
        float steps = (floor(q) + smoothstep(0.35, 0.65, fract(q))) / 6.0;
        vec3 hue = mix(vec3(dot(c / l, vec3(0.33))), c / l, 1.15);
        vec3 ink = vec3(0.10, 0.05, 0.09);
        vec3 p = mix(ink, clamp(hue, 0.0, 1.0) * steps * 1.05, smoothstep(0.06, 0.16, l));
        p = mix(ink, p, step(0.5, inside));
        p = mix(vec3(0.96, 0.92, 0.80), p, step(0.5, t.a));
        result = vec4(min(p, 1.0), 1.0) * smoothstep(0.3, 0.7, max(wide, t.a));
        return;
    }
    if (layer == 5.0) {
        // Three inks and a screen of dots: dark lines around it, flat colours, and dots where it gets darker.
        vec2 one = 1.0 / vec2(textureSize(texture0, 0));
        float inside = 1.0, wide = 0.0;
        for (int i = 0; i < 12; i++) {
            vec2 d = vec2(cos(float(i) * TAU / 12.0), sin(float(i) * TAU / 12.0));
            inside = min(inside, texture(texture0, uv + d * 0.012).a);
            wide = max(wide, texture(texture0, uv + d * 0.026).a);
        }
        vec3 flatC = pow(t.rgb / max(t.a, 0.001), vec3(0.8));
        float l = dot(flatC, vec3(0.3, 0.55, 0.15));
        vec3 hue = flatC / max(max(flatC.r, flatC.g), max(flatC.b, 0.05));
        hue = mix(vec3(0.94, 0.88, 0.72), floor(hue * 3.0 + 0.5) / 3.0, 0.72);
        vec2 q = mat2(0.88, 0.47, -0.47, 0.88) * uv * 30.0;
        float dots = length(fract(q) - 0.5);
        float dark = 1.0 - smoothstep(0.06, 0.12, dots - (0.66 - l) * 0.95);
        float gx = texture(texture0, uv + vec2(one.x * 2.5, 0.0)).g - texture(texture0, uv - vec2(one.x * 2.5, 0.0)).g;
        float gy = texture(texture0, uv + vec2(0.0, one.y * 2.5)).g - texture(texture0, uv - vec2(0.0, one.y * 2.5)).g;
        float line = smoothstep(0.22, 0.42, length(vec2(gx, gy))) + step(l, 0.17);
        vec3 ink = vec3(0.09, 0.05, 0.08);
        vec3 p = mix(hue * mix(0.86, 1.0, step(0.5, l)), ink, clamp(max(dark * 0.85, line), 0.0, 1.0));
        p = mix(ink, p, step(0.5, inside));
        p = mix(vec3(0.93, 0.87, 0.72), p, step(0.5, t.a));
        result = vec4(p, 1.0) * smoothstep(0.3, 0.7, max(wide, t.a));
        return;
    }
    if (layer == 4.0) {
        result = vec4(mix(t.rgb, vec3(1.0, 0.92, 0.72) * t.a, flash), t.a) * fragColor.a;
        return;
    }
    vec3 c = t.rgb / max(t.a, 0.001);
    float light = dot(c, vec3(0.3, 0.5, 0.2));
    // Ink never shines.
    float bright = smoothstep(0.12, 0.45, light);
    float along = dot(fragTexCoord, vec2(0.62, 0.78));
    float at = along * 1.1 + tilt.x * 1.5 - tilt.y * 1.1 + time * 0.035;
    float is_metal = layer == 0.0 || level > 0.5 && rank > 1.0 ? 1.0 - smoothstep(0.10, 0.24, distance(c, metal)) : 0.0;

    c *= 1.0 + 0.30 * (tilt.x * (0.5 - fragTexCoord.x) + tilt.y * (0.5 - fragTexCoord.y)) * 2.0;
    c *= mix(1.0, 0.78 + 0.62 * bands(at * 2.0), is_metal * (rank > 0.0 ? 1.0 : 0.45));
    if (rank > 0.0 && layer == 1.0 && level < 0.5) {
        float b = bands(at * 1.7);
        if (rank > 1.0) {
            vec3 rainbow = 0.58 + 0.42 * cos(TAU * (at * 1.3 + fragTexCoord.x * 0.5 + vec3(0.0, 0.36, 0.70)));
            c = mix(c, (0.35 + light * 1.05) * rainbow, bright * (0.12 + 0.46 * b));
        } else {
            c += vec3(0.30, 0.52, 0.52) * bright * b * 0.34;
        }
    }
    // A glint that crosses the card now and then.
    if (rank > 0.0 && layer < 2.0) {
        float g = fract(along * 0.34 - time * 0.16);
        c += vec3(1.0, 0.94, 0.8) * (smoothstep(0.012, 0.0, abs(g - 0.5)) + 0.6 * smoothstep(0.004, 0.0, abs(g - 0.525))) * bright * (is_metal + float(layer == 1.0) * (1.0 - level * 0.6)) * 0.45;
    }
    c = mix(c, vec3(1.0, 0.92, 0.72), flash);
    result = vec4(clamp(c, 0.0, 1.0), 1.0) * t.a * fragColor.a;
}
