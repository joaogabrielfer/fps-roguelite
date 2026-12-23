#version 330
in vec3 vertexPosition;
in vec2 vertexTexCoord;
in vec2 vertexTexCoord2;
in vec3 vertexNormal;
in vec4 vertexColor;
uniform mat4 mvp;
uniform mat4 matModel;
uniform float front;          // 1: always in front of the world, like the weapon
out vec3 at;
out vec3 local;
out vec3 normal;
out vec3 flatNormal;
out vec4 color;
out vec2 spot;
out float worn;
flat out int kind;
void main() {
    at = (matModel * vec4(vertexPosition, 1.0)).xyz;
    local = vertexPosition;
    normal = mat3(matModel) * vertexNormal;
    flatNormal = vertexNormal;
    color = vertexColor;
    spot = vertexTexCoord2;
    kind = int(vertexTexCoord.x + 0.5);
    worn = vertexTexCoord.y;
    gl_Position = mvp * vec4(vertexPosition, 1.0);
    // The first fiftieth of the depth belongs to the weapon.
    float z = gl_Position.z / gl_Position.w * 0.5 + 0.5;
    z = front > 0.5 ? z * 0.02 : 0.02 + z * 0.98;
    gl_Position.z = (z * 2.0 - 1.0) * gl_Position.w;
}
