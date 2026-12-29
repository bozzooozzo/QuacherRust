#version 100
precision highp float;
varying highp vec3 v_dir;
uniform sampler2D noise_map;
uniform vec4 sun_dir;
uniform vec4 sun;
uniform vec4 zenith;
uniform vec4 horizon;
uniform vec4 cloud;    // colore, copertura
uniform vec4 extra;    // esposizione, tempo, stelle

float density(vec2 p) {
    vec4 a = texture2D(noise_map, p * 0.055 + extra.y * 0.00030);
    vec4 b = texture2D(noise_map, p.yx * 0.21 + vec2(0.37, 0.11) - extra.y * 0.00045);
    float d = a.r * 0.45 + a.b * 0.27 + b.g * 0.18 + b.a * 0.10;
    float low = mix(0.66, 0.18, cloud.a);
    return smoothstep(low, low + 0.26, d);
}

void main() {
    vec3 d = normalize(v_dir);
    float up = max(d.y, 0.0);
    float s = max(dot(d, sun_dir.xyz), 0.0);
    // Aria: piu' chiara all'orizzonte, calda attorno al sole.
    float k = pow(1.0 - up, 3.2);
    vec3 color = mix(zenith.rgb, horizon.rgb, k);
    vec3 warm = sun.rgb * 0.30;
    color += warm * (pow(s, 6.0) * 0.16 * (0.35 + k) + pow(s, 64.0) * 0.25) * (1.0 - cloud.a * 0.75);
    if (extra.z > 0.0) {
        vec2 q = d.xz / (up + 0.6) * 70.0;
        vec2 cell = floor(q);
        float h = fract(sin(dot(cell, vec2(12.9898, 78.233))) * 43758.5453);
        float r = length(fract(q) - 0.5 - 0.3 * vec2(fract(h * 57.0) - 0.5, fract(h * 91.0) - 0.5));
        color += extra.z * step(0.93, h) * smoothstep(0.10, 0.0, r) * fract(h * 131.0) * min(up * 3.0, 1.0);
    }
    float disc = smoothstep(0.99985, 0.99995, s) * (1.0 - smoothstep(0.55, 0.95, cloud.a));
    color += sun.rgb * disc * 6.0;
    if (d.y > 0.0) {
        vec2 p = d.xz / (d.y + 0.09) * 2.2;
        float c = density(p);
        if (c > 0.0) {
            // Spessore verso il sole: lati in luce e ventri grigi.
            float thick = density(p + sun_dir.xz * 0.22 + 0.02);
            float light = 1.0 - 0.62 * thick;
            vec3 col = cloud.rgb * (0.56 + 0.50 * light) + warm * light * (0.35 + 0.9 * pow(s, 8.0));
            col = mix(col, horizon.rgb, pow(1.0 - up, 9.0) * 0.85);
            color = mix(color, col, c * smoothstep(0.0, 0.10, d.y) * 0.94);
        }
    } else {
        color = mix(horizon.rgb, horizon.rgb * 0.72, min(-d.y * 4.0, 1.0));
    }
    color *= extra.x;
    color = clamp((color * (2.51 * color + 0.03)) / (color * (2.43 * color + 0.59) + 0.14), 0.0, 1.0);
    gl_FragColor = vec4(pow(color, vec3(1.0 / 2.2)), 1.0);
}
