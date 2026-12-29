#version 100
attribute vec3 a_pos;
attribute vec2 a_uv;
attribute vec3 a_normal;
attribute vec4 a_tangent;
attribute vec4 a_bones;
attribute vec4 a_weights;
uniform vec4 bones[69]; // 23 ossa, 3 righe ciascuna
uniform mat4 mvp;
uniform mat4 model;
varying highp vec3 v_world;
varying highp vec2 v_uv;
varying highp vec2 v_uv2;
varying mediump vec3 v_normal;
varying mediump vec4 v_tangent;
varying mediump vec4 v_color;
vec3 turn(vec3 v, vec4 a, vec4 b, vec4 c) { return vec3(dot(a.xyz, v), dot(b.xyz, v), dot(c.xyz, v)); }
void main() {
    vec4 w = a_weights / 255.0;
    ivec4 i = ivec4(a_bones + 0.5) * 3;
    vec4 r0 = bones[i.x] * w.x + bones[i.y] * w.y + bones[i.z] * w.z + bones[i.w] * w.w;
    vec4 r1 = bones[i.x + 1] * w.x + bones[i.y + 1] * w.y + bones[i.z + 1] * w.z + bones[i.w + 1] * w.w;
    vec4 r2 = bones[i.x + 2] * w.x + bones[i.y + 2] * w.y + bones[i.z + 2] * w.z + bones[i.w + 2] * w.w;
    vec4 p = vec4(a_pos, 1.0);
    p = vec4(dot(r0, p), dot(r1, p), dot(r2, p), 1.0);
    gl_Position = mvp * p;
    v_world = (model * p).xyz;
    v_uv = a_uv;
    v_uv2 = vec2(0.0);
    v_normal = mat3(model) * turn(a_normal, r0, r1, r2);
    v_tangent = vec4(mat3(model) * turn(a_tangent.xyz, r0, r1, r2), a_tangent.w);
    v_color = vec4(1.0);
}
