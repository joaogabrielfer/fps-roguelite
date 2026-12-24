#version 330
// Something cut with a knife, hanging from a point of its picture. See cut.rs.
in vec3 vertexPosition;
in vec2 vertexTexCoord;     // how far this corner is from the edge across from it, and what all three edges and the paint are
in vec3 vertexNormal;
in vec4 vertexTangent;      // the way out of the whole thing here, and how much sky it sees
uniform mat4 held;
uniform vec3 top;
uniform vec4 place;         // where it hangs, how large, and how much higher than wide the picture is
uniform float fat;
out vec3 local;
out vec3 normal;
out vec3 near;
flat out vec3 facet;
flat out vec3 edge;
flat out int paint;
out float sky;
void main() {
    mat3 turn = mat3(held);
    vec3 q = turn * (vertexPosition - top + vertexTangent.xyz * fat);
    float w = 5.0 / (5.0 + q.z);
    int code = int(vertexTexCoord.y + 0.5);
    edge = vec3(code % 3, code / 3 % 3, code / 9 % 3);
    paint = code / 27;
    int i = gl_VertexID % 3;
    near = vec3(i == 2, i == 0, i == 1) * vertexTexCoord.x;
    local = vertexPosition;
    normal = turn * vertexNormal;
    facet = vertexNormal;
    sky = vertexTangent.w;
    gl_Position = vec4((q.xy * place.z + place.xy) * w * vec2(place.w, 1.0), q.z * 0.12, 1.0);
}
