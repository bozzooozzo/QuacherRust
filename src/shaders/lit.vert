#version 100
attribute vec3 a_pos;
attribute vec2 a_uv;
attribute vec3 a_normal;
attribute vec4 a_tangent;
attribute vec4 a_color;
attribute vec2 a_uv2;
uniform mat4 mvp;
uniform mat4 model;
varying highp vec3 v_world;
varying highp vec2 v_uv;
varying highp vec2 v_uv2;
varying mediump vec3 v_normal;
varying mediump vec4 v_tangent;
varying mediump vec4 v_color;
void main() {
    gl_Position = mvp * vec4(a_pos, 1.0);
    v_world = (model * vec4(a_pos, 1.0)).xyz;
    v_uv = a_uv;
    v_uv2 = a_uv2;
    v_normal = mat3(model) * a_normal;
    v_tangent = vec4(mat3(model) * a_tangent.xyz, a_tangent.w);
    v_color = a_color / 255.0;
}
