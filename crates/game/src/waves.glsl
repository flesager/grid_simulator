#version 100
// SPDX-License-Identifier: GPL-3.0-or-later
// How the waves look, for each pixel of the screen. `waves.rs` has the same in Rust, line for line, for the
// pictures made without a screen: change both.
precision highp float;

varying vec2 uv;
// Two sheets side by side, a pixel a cell (see `waves::Sheet`).
uniform sampler2D Texture;
// Their size, in cells, and the map cell of their top left corner.
uniform vec2 cells;
uniform vec2 corner;
// How torn the waves are, from 0 to 1, and how bright their halo is.
uniform float torn;
uniform float halo;
// How thick their white front is, 1 by default.
uniform float front;

const vec3 GROUND = vec3(10.0, 10.0, 16.0) / 255.0;

vec4 shape_at(vec2 p) {
    p = clamp(p, vec2(0.5), cells - 0.5);
    return texture2D(Texture, p / vec2(2.0 * cells.x, cells.y));
}

vec3 color_at(vec2 p) {
    p = clamp(p, vec2(0.5), cells - 0.5);
    vec4 c = texture2D(Texture, vec2(p.x + cells.x, p.y) / vec2(2.0 * cells.x, cells.y));
    return c.rgb / max(c.a, 0.004);
}

// Where one is in the wave (cosine and sine), and how strong it is: smooth from cell to cell, walls left out.
vec3 wave_at(vec2 p) {
    vec2 q = p - 0.5;
    vec2 f = fract(q);
    vec2 i = q - f;
    vec2 g = 1.0 - f;
    vec2 w0 = g * g * g / 6.0;
    vec2 w1 = 2.0 / 3.0 - 0.5 * f * f * (2.0 - f);
    vec2 w2 = 2.0 / 3.0 - 0.5 * g * g * (2.0 - g);
    vec2 w3 = f * f * f / 6.0;
    vec2 a = w0 + w1;
    vec2 b = w2 + w3;
    vec2 from = i - 0.5 + w1 / a;
    vec2 to = i + 1.5 + w3 / b;
    vec4 s = a.y * (a.x * shape_at(from) + b.x * shape_at(vec2(to.x, from.y)))
        + b.y * (a.x * shape_at(vec2(from.x, to.y)) + b.x * shape_at(to));
    float open = max(s.a, 0.25);
    // Not into the walls: one that shakes would show it.
    return vec3((s.xy - s.a * 128.0 / 255.0) * 255.0 / 127.0, s.z * smoothstep(0.12, 0.3, s.a)) / open;
}

float hash(vec2 p) {
    vec3 q = fract(p.xyx * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

float noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = p - i;
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
        mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}

vec2 turned(vec4 s) {
    return (s.xy - s.a * 128.0 / 255.0) * 255.0 / 127.0;
}

vec2 turn_at(vec2 p) {
    return turned(shape_at(p));
}

// Which way the wave goes: where one is further ahead in it.
vec2 heading(vec2 p, vec2 here) {
    vec2 across = turn_at(p + vec2(1.5, 0.0)) - turn_at(p - vec2(1.5, 0.0));
    vec2 down = turn_at(p + vec2(0.0, 1.5)) - turn_at(p - vec2(0.0, 1.5));
    vec2 way = vec2(here.x * across.y - here.y * across.x, here.x * down.y - here.y * down.x);
    return way / max(length(way), 0.001);
}

// Streaks along that way, as of something torn off at speed: from 0 to 1.
float streaks(vec2 m, vec2 way) {
    float sum = 0.0;
    for (int k = 0; k < 7; k++) {
        sum += noise((m + (2.2 * float(k) - 6.6) * way) / 2.4);
    }
    return smoothstep(0.34, 0.66, sum / 7.0);
}

float strength(vec3 wave) {
    return min(wave.z, 1.0) * smoothstep(0.22, 0.5, wave.z) * smoothstep(0.2, 0.55, length(wave.xy));
}

// How hot a wave is there, for what shines around.
float heat(vec2 p) {
    vec4 s = shape_at(p);
    // From the front to a little behind the crest, and nothing ahead.
    vec2 turn = turned(s);
    return 1.5 * s.z * s.z * max(dot(turn, vec2(0.95, 0.31)), 0.0) * max(dot(turn, vec2(0.62, -0.78)), 0.0);
}

vec3 glow(vec2 p) {
    vec3 sum = vec3(0.0);
    for (int k = 0; k < 12; k++) {
        float turn = 2.39996 * float(k);
        float far = 0.8 + 1.5 * sqrt(float(k) + 0.5);
        vec2 q = p + far * vec2(cos(turn), sin(turn));
        sum += heat(q) * color_at(q);
    }
    return sum / 12.0;
}

void main() {
    vec2 p = uv * cells;
    vec2 m = p + corner;
    vec3 wave = wave_at(p);
    float power = strength(wave);
    vec3 light = GROUND;
    if (power > 0.0) {
        vec3 color = color_at(p);
        // Before the crest (less than 0), on it, behind it.
        float phase = atan(wave.y, wave.x + 1e-5);
        float edge = smoothstep(-1.33, -1.22, phase);
        // The front, white hot: all the thicker as the wave is strong.
        float thick = 0.55 * front * (0.35 + 0.65 * smoothstep(0.3, 1.0, power));
        float white = edge * (1.0 - smoothstep(-1.22 + thick, -1.0 + 1.5 * thick, phase)) * smoothstep(0.25, 0.7, power);
        float tail = edge * (1.0 - smoothstep(-0.3, 1.9, phase));
        if (torn > 0.0) {
            // Only what is behind the front tears, each streak as long as it is bright.
            float streak = streaks(m, heading(p, wave.xy));
            float end = mix(1.9, -0.2 + 3.2 * streak, torn);
            float flames = edge * (1.0 - smoothstep(end - 1.0, end, phase)) * (0.25 + 1.1 * streak);
            tail = mix(tail, flames, torn * smoothstep(-0.9, 0.1, phase));
            // And where it is strongest, the white of the front runs down them.
            float threads = smoothstep(0.72, 0.95, streak) * smoothstep(0.4, 1.0, torn);
            white = max(white, threads * edge * (1.0 - smoothstep(-0.6, 0.9, phase)) * smoothstep(0.4, 0.8, power));
        }
        light = mix(light, color, min(power * tail, 1.0));
        // It heats as metal does: green comes before blue, so that red goes through orange, never pink;
        // the sooner blue, the more of it there is.
        float cold = clamp(1.6 * color.b / max(color.r, 0.01), 0.0, 1.0);
        white = min(white, 1.0);
        light = mix(light, vec3(1.0), vec3(white, pow(white, 1.3), pow(white, mix(2.6, 1.0, cold))));
    }
    if (halo > 0.0) {
        light += halo * glow(p);
    }
    gl_FragColor = vec4(light, 1.0);
}
