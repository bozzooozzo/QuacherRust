#version 100
attribute vec2 a_pos;
attribute vec3 a_dir;
varying highp vec3 v_dir;
void main() {
    gl_Position = vec4(a_pos, 0.99999, 1.0);
    v_dir = a_dir;
}
