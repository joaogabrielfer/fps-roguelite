#version 330
// Presses a print into metal from behind: only light and shadow, to lay over a plate.
in vec2 fragTexCoord;
in vec4 fragColor;
uniform sampler2D texture0;
out vec4 result;

// How high the metal stands here: the shape itself is raised, and the lines are pushed back in.
float high(vec2 uv) {
    float sum = 0.0, cut = 0.0;
    vec2 one = 1.0 / vec2(textureSize(texture0, 0));
    for (int j = -2; j <= 2; j++) for (int i = -2; i <= 2; i++) {
        vec4 t = textureLod(texture0, uv + vec2(i, j) * one * 6.0, 2.0);
        sum += t.a;
    }
    for (int j = -1; j <= 1; j++) for (int i = -1; i <= 1; i++) {
        vec4 t = textureLod(texture0, uv + vec2(i, j) * one * 1.5, 0.5);
        cut += t.a * (1.0 - step(0.3, t.g / max(t.a, 0.01)));
    }
    return sum / 25.0 * 2.6 - cut / 9.0 * 0.9;
}
void main() {
    vec2 uv = fragTexCoord, one = 2.0 / vec2(textureSize(texture0, 0));
    float x = high(uv + vec2(one.x, 0.0)) - high(uv - vec2(one.x, 0.0)), y = high(uv + vec2(0.0, one.y)) - high(uv - vec2(0.0, one.y));
    // Upside down, so up is down.
    float l = dot(vec2(-x, -y), vec2(-0.6, 0.8)) * 1.5;
    vec4 t = texture(texture0, uv);
    float line = t.a * (1.0 - step(0.3, t.g / max(t.a, 0.01)));
    float dark = clamp(-l, 0.0, 0.85) + line * 0.42, bright = clamp(l, 0.0, 0.85) * (1.0 - line * 0.5);
    float a = max(dark, bright);
    result = vec4(mix(vec3(0.09, 0.06, 0.09), vec3(1.0, 0.97, 0.88), bright / max(bright + dark, 0.001)), min(a, 1.0) * fragColor.a);
}
