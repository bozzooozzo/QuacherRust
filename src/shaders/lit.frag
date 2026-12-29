#version 100
precision highp float;
varying highp vec3 v_world;
varying highp vec2 v_uv;
varying highp vec2 v_uv2;
varying mediump vec3 v_normal;
varying mediump vec4 v_tangent;
varying mediump vec4 v_color;
uniform sampler2D albedo_map;
uniform sampler2D normal_map;
uniform sampler2D orm_map;
uniform sampler2D light_map;
uniform sampler2D noise_map;
uniform vec4 tint;
uniform vec4 params;   // ruvidita', metallo, luce propria, soglia alfa
uniform vec4 extra;    // sole, esposizione, luce nei vertici, oggetto mobile
uniform vec4 local;    // cielo, rimbalzo, lampade nel punto dell'oggetto; w = superficie da variare
uniform vec4 lamp;
uniform vec4 eye;
uniform vec4 sun_dir;
uniform vec4 sun;
uniform vec4 sky;
uniform vec4 ground;
uniform vec4 fog;      // rgb, densita'
uniform vec4 flash;    // posizione, raggio
uniform vec4 flash_color;

void main() {
    vec4 tex = texture2D(albedo_map, v_uv);
    vec3 orm = texture2D(orm_map, v_uv).rgb;
    vec3 relief_map = texture2D(normal_map, v_uv).xyz;
    bool raw = local.w > 1.5; // mappe private: la luce ambiente ha gia' il suo colore
    if (local.w > 0.5 && !raw) {
        // Terreni e rocce: a chiazze la stessa texture piu' larga e spostata, cosi' la ripetizione non si vede.
        vec2 wide = v_uv * 0.43 + vec2(0.37, 0.61);
        float k = smoothstep(0.42, 0.58, texture2D(noise_map, v_uv * 0.11).g);
        tex = mix(tex, texture2D(albedo_map, wide), k);
        orm = mix(orm, texture2D(orm_map, wide).rgb, k);
        relief_map = mix(relief_map, texture2D(normal_map, wide).xyz, k);
    }
    float alpha = tex.a * tint.a * (raw && extra.z < 0.5 ? v_color.a : 1.0);
    if (alpha < params.w) discard;
    vec3 base = tex.rgb * tex.rgb * (tex.rgb * 0.305 + 0.695) * tint.rgb; // sRGB -> lineare
    float rough = clamp(orm.g * params.x, 0.05, 1.0);
    float metal = params.z < 0.0 ? 0.0 : clamp(orm.b * params.y, 0.0, 1.0);
    float ao = orm.r;

    // Luce: sole, cielo, rimbalzo, lampade (radici quadrate).
    vec4 l4 = mix(texture2D(light_map, v_uv2), v_color, extra.z);
    l4 *= l4;
    float sunlight = extra.x * l4.r;
    vec3 around = local.xyz * l4.gba;
    around.x += extra.w * 0.16 * max(1.0 - around.x, 0.0); // i personaggi non spariscono mai nel buio
    if (extra.z < 0.5) { base *= v_color.rgb; if (!raw) ao *= v_color.a; }

    vec3 vn = normalize(v_normal);
    vec3 t = normalize(v_tangent.xyz);
    vec3 b = cross(vn, t) * v_tangent.w;
    vec3 nm = relief_map * 2.0 - 1.0;
    vec3 n = normalize(t * nm.x + b * nm.y + vn * nm.z);

    // Macchie larghe in spazio mondo: rompono la ripetizione delle texture.
    if (extra.w < 0.5 && !raw) {
        vec2 q = (abs(vn.y) > 0.7 ? v_world.xz : vec2(v_world.x + v_world.z, v_world.y)) * 0.00061;
        vec4 big = texture2D(noise_map, q);
        base *= 0.80 + 0.40 * (big.r * 0.6 + big.b * 0.4);
        rough = clamp(rough * (0.88 + 0.24 * big.g), 0.05, 1.0);
    }

    vec3 v = normalize(eye.xyz - v_world);
    vec3 l = sun_dir.xyz;
    vec3 h = normalize(v + l);
    float nl = max(dot(n, l), 0.0);
    float nv = max(dot(n, v), 0.001);
    float nh = max(dot(n, h), 0.0);
    vec3 f0 = mix(vec3(0.04), base, metal);
    vec3 diffuse = base * (1.0 - metal);

    float a2 = rough * rough * rough * rough;
    float d = nh * nh * (a2 - 1.0) + 1.0;
    float spec = min(a2 / (3.1416 * d * d) * 0.25 / max(mix(nl * nv, 1.0, rough * 0.5), 0.05), 12.0);
    float vh = 1.0 - max(dot(h, v), 0.0);
    float vh2 = vh * vh;
    vec3 fres = f0 + (1.0 - f0) * vh2 * vh2 * vh;
    vec3 color = (diffuse / 3.1416 + fres * spec) * sun.rgb * nl * sunlight * 1.6;

    // Diffusa: cielo dall'alto, terra dal basso; il rilievo si vede anche in ombra.
    float relief = 1.0 + 0.8 * dot(n - vn, vec3(l.x * 0.7, 0.55, l.z * 0.7));
    vec3 bounce = around.y * sun.rgb * vec3(0.52, 0.47, 0.40) + around.z * lamp.rgb;
    float up = n.y * 0.5 + 0.5;
    vec3 ambient = (raw ? around : mix(ground.rgb, sky.rgb, up) * around.x + bounce) * ao * relief;
    vec3 r = reflect(-v, n);
    vec3 env = (raw ? around : mix(ground.rgb, sky.rgb * 1.25, smoothstep(-0.25, 0.35, r.y)) * around.x + bounce) * ao;
    float g = 1.0 - nv;
    float g2 = g * g;
    vec3 fenv = f0 + (max(vec3(1.0 - rough), f0) - f0) * g2 * g2 * g;
    color += diffuse * ambient + env * fenv;
    // Un filo di luce sul bordo stacca giocatori e oggetti dallo sfondo.
    color += extra.w * g2 * g * (0.10 * sky.rgb + 0.05) * (0.4 + 0.6 * around.x);

    vec3 toflash = flash.xyz - v_world;
    float fall = clamp(1.0 - dot(toflash, toflash) / max(flash.w * flash.w, 1.0), 0.0, 1.0);
    color += diffuse * flash_color.rgb * fall * fall * max(dot(n, normalize(toflash + vec3(0.001))), 0.0);
    color += base * (params.z < 0.0 ? -params.z * orm.b : params.z);

    float dist = length(eye.xyz - v_world);
    float haze = 1.0 - exp(-dist * fog.a);
    color = mix(color, fog.rgb, haze);
    color *= extra.y;
    color = clamp((color * (2.51 * color + 0.03)) / (color * (2.43 * color + 0.59) + 0.14), 0.0, 1.0);
    gl_FragColor = vec4(pow(color, vec3(1.0 / 2.2)), alpha);
}
