#version 330
// The little picture of a sign on its note: three tones of each colour, like a print.
in vec3 normal;
in vec4 color;
uniform vec3 chain;           // this colour is left out
out vec4 result;
void main() {
    if (distance(color.rgb, chain) < 0.03) discard;
    float l = dot(normalize(normal), normalize(vec3(-0.45, 0.65, 0.62)));
    float tone = l > 0.62 ? 1.22 : l > 0.12 ? 0.86 : 0.46;
    result = vec4(min(color.rgb * tone + (l > 0.62 ? 0.05 : 0.0), 1.0), 1.0);
}
