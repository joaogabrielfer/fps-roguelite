#version 330
// The kinds are listed in gfx.rs, at Paint.
in vec3 at;
in vec3 local;
in vec3 normal;
in vec3 flatNormal;
in vec4 color;
in vec2 spot;
in float worn;                // 1 deep in a fold or a corner of a model
flat in int kind;
uniform sampler2D texture0;   // one pattern in each channel: slabs, cobbles, plaster, roof tiles
uniform sampler2D texture1;   // light that was worked out when the map was loaded, and how open each place is
uniform sampler2D texture2;   // dirt: stains, streaks, gravel, scratches
uniform sampler2D texture3;   // cloth, wood, metal, painted paper
uniform float dots;           // how many dots a pattern has
uniform float tile;           // metres of a model that one pattern covers
uniform float dirt;
uniform float gravel;
uniform vec3 eye;
uniform vec3 skyTop;
uniform vec3 skyMid;
uniform vec3 skyLow;
uniform vec3 moonFrom;
uniform vec3 moonLight;
uniform float fogFar;
uniform float grain;
#ifdef CROWD
flat in vec4 itsAround;       // and how much of the moon it sees
flat in vec4 itsLamps;        // and how white it is
flat in vec4 itsTint;
#define around itsAround.xyz
#define moonSeen itsAround.w
#define lamps itsLamps.xyz
#define flash itsLamps.w
#define tint itsTint
const float baked = 0.0;
#else
uniform float flash;
uniform float baked;          // 1: use texture1. 0: use the three below
uniform vec3 around;
uniform vec3 lamps;
uniform float moonSeen;
uniform vec4 tint;
uniform float thin;           // this much of it is left out, dot by dot
#endif
uniform vec3 candle;
uniform float candlePower;
out vec4 result;

const float METRES = 8.0;     // size of the pattern on maps

// Sharp dots up close that don't shimmer: only their edges are blended, and far away smaller copies are used.
vec4 sharp(sampler2D what, vec2 uv) {
    vec2 dx = dFdx(uv), dy = dFdy(uv);
    vec2 t = uv * dots;
    vec2 w = max(abs(dx) + abs(dy), vec2(1e-6)) * dots;
    vec2 seam = floor(t + 0.5);
    t = seam + clamp((t - seam) / w, -0.5, 0.5);
    return textureGrad(what, t / dots, dx, dy);
}
vec3 sky(vec3 d) {
    float h = clamp(d.y, 0.0, 1.0);
    vec3 c = mix(skyLow, skyMid, smoothstep(0.0, 0.26, h));
    c = mix(c, skyTop, smoothstep(0.12, 0.75, h));
    float m = max(dot(d, moonFrom), 0.0);
    return c + vec3(0.30, 0.22, 0.30) * pow(m, 14.0) * 0.5 + vec3(0.5, 0.42, 0.36) * pow(m, 180.0) * 0.5;
}
// Clouds in a storm. They lie on a flat ceiling, drift, and have few steps of brightness like everything else.
uniform vec4 storm;           // how much of the sky they cover, water on the walls, lightning, time
uniform vec2 boltFrom;        // where the lightning is
float lump(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    vec4 h = fract(sin(vec4(dot(i, vec2(127.1, 311.7)), dot(i + vec2(1, 0), vec2(127.1, 311.7)), dot(i + vec2(0, 1), vec2(127.1, 311.7)), dot(i + vec2(1, 1), vec2(127.1, 311.7)))) * 43758.5453);
    return mix(mix(h.x, h.y, f.x), mix(h.z, h.w, f.x), f.y);
}
vec3 clouds(vec3 d, vec3 c) {
    if (storm.x <= 0.01 || d.y < 0.0) return c;
    vec2 p = d.xz / (d.y + 0.16) * 1.15 + storm.w * vec2(0.022, -0.013);
    float n = lump(p) * 0.5 + lump(p * 2.3 + 7.0) * 0.3 + lump(p * 5.1 + 19.0) * 0.2;
    // The ones in front of the moon are always thick.
    float m = max(dot(d, moonFrom), 0.0);
    float there = smoothstep(0.62 - storm.x * 0.42, 0.74 - storm.x * 0.34, n + pow(m, 40.0) * 0.16 * storm.x);
    float lit = floor(n * 9.0) / 9.0;
    vec3 body = mix(skyMid * 0.42, skyLow * 0.80, lit) + vec3(0.42, 0.34, 0.36) * pow(m, 26.0) * (0.75 - lit) * 0.8;
    vec2 way = normalize(d.xz + vec2(1e-5));
    float bolt = storm.z * smoothstep(0.35, 1.0, dot(way, boltFrom)) * (1.0 - smoothstep(0.05, 0.75, d.y));
    body += vec3(0.44, 0.42, 0.62) * bolt * (0.35 + 0.9 * lit);
    return mix(c + vec3(0.20, 0.19, 0.30) * bolt, body, there * min(storm.x * 1.6, 1.0));
}
// The light of the houses you can leave through: out of the door onto the street, over the sign, and in the room behind.
uniform float ways;
uniform vec4 wayAt[4];        // the doorstep, and how high the lower half of the door still is
uniform vec4 wayOut[4];       // out to the street, and half the width of the room
uniform vec4 wayLeft[4];      // light on the left half, and half the width of the door
uniform vec4 wayRight[4];     // and on the right one, and the height of the door
vec3 houses(vec3 n) {
    vec3 sum = vec3(0.0);
    for (int i = 0; i < int(ways); i++) {
        vec3 d = at - wayAt[i].xyz;
        if (dot(d, d) > 700.0) continue;
        vec3 o = wayOut[i].xyz;
        vec3 side = vec3(o.z, 0.0, -o.x);
        vec3 p = vec3(dot(d, side), d.y, dot(d, o));
        vec3 m = vec3(dot(n, side), n.y, dot(n, o));
        const vec3 LAMP = vec3(0.0, 2.75, -1.55);
        const vec3 WARM = vec3(1.0, 0.62, 0.28);
        vec3 to = LAMP - p;
        float r = dot(to, to);
        float k = max(dot(m, to) / sqrt(r), 0.0);
        if (p.z < -0.04) {
            if (abs(p.x) > wayOut[i].w + 0.2 || p.y > 3.6 || p.y < -0.1 || p.z < -3.5) continue;
            vec3 c = mix(wayLeft[i].rgb, wayRight[i].rgb, smoothstep(-0.9, 0.9, p.x));
            sum += mix(c, WARM * dot(c, vec3(0.6)), 0.62) * (0.22 + k) * 21.0 / (0.8 + r * 0.5);
            continue;
        }
        // Where the way from the lamp to here goes through the door.
        vec2 q = mix(LAMP.xy, p.xy, -LAMP.z / (p.z - LAMP.z));
        float s = 0.03 + min(p.z, 9.0) * 0.022;
        float open = smoothstep(s, -s, abs(q.x) - wayLeft[i].w) * smoothstep(-s, s, q.y - wayAt[i].w) * smoothstep(s, -s, q.y - wayRight[i].w);
        vec3 c = mix(wayLeft[i].rgb, wayRight[i].rgb, smoothstep(-0.35, 0.35, q.x));
        sum += c * open * (0.25 + 0.75 * k) * 15.0 / (1.0 + r * 0.09);
        // And the lamps under the sign.
        to = vec3(clamp(p.x, -1.0, 1.0), 4.1, 2.7) - p;
        r = dot(to, to);
        c = mix(wayLeft[i].rgb, wayRight[i].rgb, smoothstep(-1.2, 1.2, p.x));
        sum += mix(c, WARM * dot(c, vec3(0.6)), 0.35) * (0.25 + 0.75 * max(dot(m, to) / sqrt(r), 0.0)) * 9.0 / (0.8 + r * r * 0.10);
    }
    return sum;
}
void main() {
#ifndef CROWD
    if (thin > 0.0) {
        // An even pattern of 4 by 4 dots, so it never crawls.
        ivec2 q = ivec2(gl_FragCoord.xy) & 3;
        int a = q.x ^ q.y, b = q.y;
        float even = (float(((a & 1) << 3) | ((b & 1) << 2) | (a & 2) | ((b & 2) >> 1)) + 0.5) / 16.0;
        if (even < thin) discard;
    }
#endif
    vec3 c = color.rgb;
    if (kind == 4) { result = vec4(c, color.a); return; }
    if (kind == 5) {
        vec3 d = normalize(local);
        c = sky(d);
        float m = dot(d, moonFrom);
        vec3 side = normalize(cross(moonFrom, vec3(0.0, 1.0, 0.0)));
        vec2 on = vec2(dot(d, side), dot(d, cross(side, moonFrom))) / 0.062;
        float disc = 1.0 - smoothstep(0.97, 1.0, length(on));
        if (m > 0.0 && disc > 0.0) {
            float spots = smoothstep(0.34, 0.30, distance(on, vec2(-0.35, 0.3))) + smoothstep(0.24, 0.20, distance(on, vec2(0.12, 0.52)))
                + smoothstep(0.30, 0.26, distance(on, vec2(0.25, -0.2))) + smoothstep(0.14, 0.10, distance(on, vec2(-0.3, -0.45)));
            c = mix(c, vec3(0.97, 0.88, 0.70) - 0.10 * min(spots, 1.0), disc);
        }
        c = clouds(d, c);
        result = vec4(c, 1.0);
        return;
    }
    vec3 way = at - eye;
    float far = length(way);
    float fog = 1.0 - exp(-pow(far / fogFar, 2.0));
    vec3 behind = sky(normalize(vec3(way.x, 0.0, way.z) + vec3(1e-5)));
    if (kind == 3) { result = vec4(mix(c, behind, fog * 0.6), color.a); return; }
    if (kind == 15) {
        // Land far away keeps its colour and fades into the air.
        float k = smoothstep(35.0, 230.0, length(way.xz)) * 0.72;
        result = vec4(mix(c, behind * 0.86, k), 1.0);
        return;
    }
    if (kind == 8) {
        // A soft shadow, one metre across.
        float k = 1.0 - smoothstep(0.12, 0.5, length(local.xz));
        result = vec4(0.03, 0.02, 0.07, k * 0.62 * (1.0 - fog));
        return;
    }

    float l = length(normal);
    vec3 n = l > 0.01 ? normal / l : vec3(0.0, 1.0, 0.0);
    float shine = 0.0;
    float wetWall = 0.0;
    if (kind == 14) {
        // Blood: thick in some places, and still wet.
        vec4 d = sharp(texture2, at.xz / 3.0 + at.y * 0.17);
        c *= 0.62 + d.r * 0.62;
        c *= 0.80 + d.b * 0.40;
        shine = 0.55 * d.r;
    }
    float open = baked > 0.5 ? texture(texture1, spot).a : 1.0;
    if (kind >= 10 && kind < 14) {
        // Things that move carry their pattern with them.
        vec3 a = abs(flatNormal);
        vec2 p = a.y > a.x && a.y > a.z ? local.xz : (a.x > a.z ? local.zy : local.xy);
        if (kind == 11) p = a.y > a.x || a.x > a.y ? (a.x > a.y ? local.yz : local.xz) : local.xy;
        vec2 uv = p / tile;
        vec4 t = sharp(texture3, uv);
        float k = kind == 10 ? t.r : kind == 11 ? t.g : kind == 12 ? t.b : t.a;
        vec4 d = sharp(texture2, uv * 0.7 + 0.31);
        c *= mix(1.0, k * 1.35, grain);
        c *= mix(1.0, 0.72 + d.b * 0.56, gravel * 0.7);
        // Dirt sits in the folds and at the hem.
        float g = clamp(worn * 0.9 + d.r * 0.55 * (0.4 + worn), 0.0, 1.0) * min(dirt, 1.3);
        c = mix(c, c * vec3(0.34, 0.26, 0.22) + vec3(0.02, 0.012, 0.006), min(g, 0.92));
        shine = kind == 12 ? 0.9 * k : kind == 13 ? 0.18 : 0.0;
    } else if (kind != 0 && kind != 14) {
        vec3 a = abs(n);
        vec2 p = a.y > 0.5 ? at.xz : (a.x > a.z ? at.zy : at.xy);
        vec2 q = vec2(p.x, -p.y);
        // Roof tiles run down the roof.
        if (kind == 7 && a.x > a.z) p = p.yx;
        vec4 t = sharp(texture0, p / METRES);
        vec4 d = sharp(texture2, q / METRES);
        // The same patterns again, much larger, so the repetition can't be seen.
        float wide = texture(texture2, p / (METRES * 5.3) + 0.37).r;
        float k = kind == 1 ? t.r : kind == 2 ? t.g : kind == 7 ? t.a : t.b;
        c *= mix(1.0, k * 1.35, grain);
        c *= mix(1.0, 0.66 + d.b * 0.68, gravel);
        if (dirt > 0.0) {
            bool wall = a.y < 0.5;
            float corner = 1.0 - open;
            // Dark where nobody sweeps, and patches everywhere.
            float g = smoothstep(0.18, 0.85, corner + d.r * 0.35 - 0.08) * 0.85;
            g = max(g, d.r * (0.25 + 0.55 * wide) * (wall ? 0.65 : 0.8));
            if (wall) g = max(g, d.g * (0.35 + 0.5 * wide));
            g *= dirt;
            // Soot on the walls, mud on the floor, and something green where it's always wet.
            vec3 filth = wall ? vec3(0.40, 0.33, 0.33) : vec3(0.42, 0.33, 0.27);
            filth = mix(filth, vec3(0.30, 0.38, 0.27), smoothstep(0.45, 0.9, corner) * 0.7);
            c = mix(c, c * filth, clamp(g, 0.0, 0.95));
            c *= mix(1.0, d.a, min(dirt, 1.0) * 0.6);
        }
        if (storm.y > 0.01 && a.y < 0.35) {
            // Dirty water finds its way down: thin runs that wander a little, each with drops on its way.
            float x = p.x * 2.6, i = floor(x);
            float h = fract(sin(i * 78.233) * 43758.5453), h2 = fract(h * 57.31);
            if (h < storm.y * 0.62) {
                float bend = (lump(vec2(i * 3.7, p.y * 0.9)) - 0.5) * 0.5;
                float off = abs(x - i - 0.5 - bend * 0.7 - (h2 - 0.5) * 0.35);
                float wide = 0.07 + 0.10 * h2;
                float run = smoothstep(wide, wide * 0.4, off);
                float beads = smoothstep(0.62, 0.95, lump(vec2(i, p.y * (1.6 + h2) + storm.w * (1.5 + h2 * 1.4))));
                float down = 0.55 + 0.45 * lump(vec2(i * 5.1, p.y * 0.35));
                c = mix(c, c * vec3(0.38, 0.33, 0.30), run * down * min(storm.y * 1.5, 1.0) * 0.95);
                wetWall = run * (0.3 + 1.6 * beads) * storm.y;
            }
        }
    }

    if (kind == 9) {
        // Cloth: every other stripe is cream.
        float x = abs(n.x) > 0.7 ? at.z : at.x;
        c = mix(c, vec3(0.93, 0.86, 0.72), step(0.5, fract(x * 1.0)));
    }

    // Below 0 it is no tint but a coat of wax: poured over them, so it lies on everything that looks up and runs down
    // in drips. Their own colours stay between those.
    float wax = 0.0;
    if (tint.a < 0.0) {
        float turn = atan(local.z, local.x) * 3.18;
        float col = floor(turn), h = fract(sin(col * 41.3 + 7.0) * 4375.5), across = abs(fract(turn) - 0.5);
        // Each drip ends somewhere, in a thicker drop.
        float ends = fract(local.y * (0.9 + h * 0.6) + h * 5.0);
        float wide = mix(0.15, 0.30, h) * (1.0 + 0.6 * smoothstep(0.22, 0.05, ends));
        float drip = step(0.22, h) * smoothstep(wide, wide * 0.75, across) * smoothstep(0.0, 0.06, ends) * step(ends, 0.35 + 0.6 * h);
        wax = max(smoothstep(0.58, 0.66, n.y + 0.5 * (lump(local.xz * 16.0) - 0.5)), drip) * -tint.a;
        c = mix(mix(c, vec3(0.90, 0.80, 0.58), 0.06), vec3(0.94, 0.80, 0.52), wax * 0.90);
    }
    vec3 light;
    if (baked > 0.5) {
        light = texture(texture1, spot).rgb;
        light *= light * 4.0;
    } else {
        light = around * (1.5 + 0.5 * n.y) + lamps * (0.85 + 0.15 * n.y)
            + moonLight * moonSeen * max(dot(n, moonFrom), 0.0);
        // A thin bright edge, so people stand out from the dark behind them.
        float edge = 1.0 - abs(dot(n, way / max(far, 0.001)));
        if (l > 0.01) light += (moonLight * 0.5 + around) * edge * edge * edge * 0.8;
    }
    if (ways > 0.0) light += houses(n);
    vec3 to = candle - at;
    float near = length(to);
    light += vec3(1.0, 0.62, 0.28) * candlePower * exp(-near * near / 16.0) * (0.45 + 0.55 * max(dot(n, to / max(near, 0.001)), 0.0));

    c = pow(c, vec3(2.2)) * light + light * wetWall * vec3(0.10, 0.095, 0.11);
    if (shine > 0.0) {
        // The moon and the candle on metal.
        vec3 v = -way / max(far, 0.001);
        float m = pow(max(dot(n, normalize(moonFrom + v)), 0.0), 24.0) * (0.3 + 0.7 * moonSeen);
        float f = pow(max(dot(n, normalize(to / max(near, 0.001) + v)), 0.0), 18.0) * candlePower * exp(-near * near / 16.0);
        c += (moonLight * m * 0.5 + vec3(1.0, 0.62, 0.28) * f) * shine * (1.0 - worn);
    }
    if (wax > 0.0) {
        // It shines a little.
        vec3 v = -way / max(far, 0.001);
        float m = pow(max(dot(n, normalize(moonFrom + v)), 0.0), 20.0) * (0.3 + 0.7 * moonSeen);
        c += (moonLight * m * 0.35 + light * 0.05) * wax;
    }
    c = pow(c, vec3(1.0 / 2.2));
    c = mix(c, vec3(1.0, 0.95, 0.85), flash);
    c = mix(c, tint.rgb, max(tint.a, 0.0));
    result = vec4(mix(c, behind, fog), color.a);
}
