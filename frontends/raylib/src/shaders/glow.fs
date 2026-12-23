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
    for (int i = -6; i <= 6; i++) {
        float k = exp(-float(i * i) / 14.0);
        vec3 c = texture(texture0, fragTexCoord + way * float(i)).rgb;
        if (from >= 0.0) c *= smoothstep(from, from + 0.35, max(c.r, max(c.g, c.b)));
        sum += c * k;
        all += k;
    }
    result = vec4(sum / all, 1.0);
}
