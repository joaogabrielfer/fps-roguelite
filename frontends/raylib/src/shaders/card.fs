#version 330
// One layer of a card: its scene, its frame, the picture on top, or a shadow.
in vec2 fragTexCoord;
in vec4 fragColor;
uniform sampler2D texture0;
uniform float layer;    // 0 paper, 1 scene, 2 picture, 3 shadow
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
