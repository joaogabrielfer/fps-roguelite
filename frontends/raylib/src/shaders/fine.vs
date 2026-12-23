#version 330
in vec3 vertexPosition;
in vec2 vertexTexCoord;     // how much of it is metal
in vec3 vertexNormal;
in vec4 vertexColor;        // the light on it, half as bright, and how much it shines
uniform mat4 mvp;
uniform mat4 matModel;
out vec3 at;
out vec3 local;
out vec3 normal;
out vec4 color;
out float metal;
void main() {
    at = (matModel * vec4(vertexPosition, 1.0)).xyz;
    local = vertexPosition;
    normal = mat3(matModel) * vertexNormal;
    color = vertexColor;
    metal = vertexTexCoord.x;
    gl_Position = mvp * vec4(vertexPosition, 1.0);
}
