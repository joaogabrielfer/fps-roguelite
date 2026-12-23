#version 330
// The bright parts of the picture, blurred. Runs twice: sideways, then up and down.
in vec2 fragTexCoord;
uniform sampler2D texture0;
uniform vec2 way;             // one step, as part of the picture
uniform float from;           // only what is brighter than this. Below zero: everything
out vec4 result;
void main() {
    vec3 sum = vec3(0.0);
    float all = 0.0;
    // Between two dots the card gives both at once.
    const float AT[7] = float[7](-5.35, -3.42, -1.49, 0.0, 1.49, 3.42, 5.35);
    const float MUCH[7] = float[7](0.2444, 0.7605, 1.6828, 1.0, 1.6828, 0.7605, 0.2444);
    for (int i = 0; i < 7; i++) {
        float k = MUCH[i];
        vec3 c = texture(texture0, fragTexCoord + way * AT[i]).rgb;
        if (from >= 0.0) c *= smoothstep(from, from + 0.35, max(c.r, max(c.g, c.b)));
        sum += c * k;
        all += k;
    }
    result = vec4(sum / all, 1.0);
}
