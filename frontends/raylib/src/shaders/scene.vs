#version 330
// Corners jump between points of a coarse grid, like on old consoles.
in vec3 vertexPosition;
in vec2 vertexTexCoord;
in vec3 vertexNormal;
in vec4 vertexColor;
uniform mat4 mvp;
uniform mat4 matModel;
uniform vec2 grid;
out vec3 at;
out vec3 local;
out vec3 normal;
out vec4 color;
flat out float kind;
void main() {
    vec4 world = matModel * vec4(vertexPosition, 1.0);
    at = world.xyz;
    local = vertexPosition;
    normal = mat3(matModel) * vertexNormal;
    color = vertexColor;
    kind = vertexTexCoord.x;
    vec4 p = mvp * vec4(vertexPosition, 1.0);
    if (grid.x > 0.0 && p.w > 0.05) p.xy = floor(p.xy / p.w * grid + 0.5) / grid * p.w;
    gl_Position = p;
}
