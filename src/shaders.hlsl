cbuffer Params : register(b0)
{
    // x = time (seconds), y = buffer width, z = buffer height, w = ken_burns_enabled (0 or 1)
    float4 time_res_scale;
    // xy = uv scale, zw = uv offset
    float4 uv_rect;
};

Texture2D imgTex : register(t0);
SamplerState imgSamp : register(s0);

struct VSOut
{
    float4 pos : SV_POSITION;
    float2 uv  : TEXCOORD0;
};

VSOut vs_fullscreen(uint id : SV_VertexID)
{
    VSOut o;
    float2 p = float2((id == 2) ? 3.0 : -1.0, (id == 1) ? 3.0 : -1.0);
    o.pos = float4(p, 0.0, 1.0);
    // Top-left origin UV (0,0) -> (1,1) matching image/canvas coordinates.
    o.uv = float2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    return o;
}

float hash21(float2 p)
{
    p = frac(p * float2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return frac(p.x * p.y);
}

float value_noise(float2 p)
{
    float2 i = floor(p);
    float2 f = frac(p);
    float2 u = f * f * (3.0 - 2.0 * f);
    float a = hash21(i);
    float b = hash21(i + float2(1.0, 0.0));
    float c = hash21(i + float2(0.0, 1.0));
    float d = hash21(i + float2(1.0, 1.0));
    return lerp(lerp(a, b, u.x), lerp(c, d, u.x), u.y);
}

float fbm3(float2 p)
{
    float v = 0.0;
    float a = 0.5;
    for (int i = 0; i < 3; i++)
    {
        v += a * value_noise(p);
        p = p * 2.03 + float2(17.1, 31.7);
        a *= 0.5;
    }
    return v;
}

float star_layer(float2 uv, float scale, float t, float density)
{
    float2 g = uv * scale;
    float2 id = floor(g);
    float2 f = frac(g) - 0.5;
    float rnd = hash21(id);
    if (rnd < density) return 0.0;
    float2 offset = (float2(hash21(id + 3.1), hash21(id + 7.4)) - 0.5) * 0.7;
    float d = length(f - offset);
    float twinkle = 0.45 + 0.55 * sin(t * (1.2 + rnd * 3.0) + rnd * 6.2831853);
    float core = smoothstep(0.11, 0.015, d);
    return core * twinkle;
}

// --- 1. Aurora Borealis ---
float4 ps_aurora(VSOut i) : SV_TARGET
{
    float t = time_res_scale.x;
    float2 uv = i.uv;
    float aspect = max(0.5, time_res_scale.y / max(1.0, time_res_scale.z));

    // Deep arctic night gradient.
    float3 sky = lerp(float3(0.012, 0.020, 0.055), float3(0.027, 0.047, 0.133), smoothstep(0.0, 0.42, uv.y));
    sky = lerp(sky, float3(0.043, 0.098, 0.200), smoothstep(0.35, 0.78, uv.y));
    sky = lerp(sky, float3(0.020, 0.067, 0.125), smoothstep(0.75, 1.0, uv.y));

    // Soft polar glow.
    float2 glow_p = float2((uv.x - 0.5) * aspect, uv.y - 0.42);
    float polar_d = length(glow_p);
    sky += float3(0.078, 0.722, 0.651) * exp(-polar_d * polar_d * 4.5) * 0.16;
    sky += float3(0.220, 0.741, 0.973) * exp(-polar_d * polar_d * 2.2) * 0.08;

    // Twinkling stars (upper sky).
    float star_mask = smoothstep(0.84, 0.20, uv.y);
    float s1 = star_layer(float2(uv.x * aspect, uv.y), 26.0, t, 0.88);
    float s2 = star_layer(float2(uv.x * aspect + 4.3, uv.y + 1.7), 44.0, t * 0.8, 0.92);
    float3 star_col = lerp(float3(0.77, 0.71, 0.99), float3(0.65, 0.95, 0.99), hash21(floor(uv * 26.0)));
    sky += star_col * (s1 * 0.85 + s2 * 0.55) * star_mask;

    // Flowing aurora curtains.
    float3 col = sky;
    float3 c_green = float3(0.18, 0.85, 0.74);
    float3 c_cyan  = float3(0.22, 0.74, 0.97);
    float3 c_vio   = float3(0.55, 0.36, 0.96);

    float wave1 = sin(uv.x * 5.6 + t * 0.34) * 0.07 + cos(uv.x * 11.2 - t * 0.24) * 0.025;
    float bot1 = 0.52 + wave1;
    float h1 = 0.28 + 0.09 * sin(uv.x * 9.0 + t * 0.42);
    float n1 = fbm3(float2(uv.x * 7.5 + t * 0.08, uv.y * 1.8 - t * 0.04));
    float band1 = smoothstep(bot1, bot1 - 0.045, uv.y) * smoothstep(bot1 - h1, bot1 - 0.03, uv.y);
    float streak1 = 0.55 + 0.45 * sin(uv.x * 28.0 + n1 * 6.0 + t * 0.5);
    float3 aur1 = lerp(c_green, c_cyan, saturate((bot1 - uv.y) / max(0.01, h1)));
    col = 1.0 - (1.0 - col) * (1.0 - aur1 * band1 * streak1 * 0.72);

    float wave2 = sin(uv.x * 4.2 - t * 0.27 + 1.9) * 0.085 + cos(uv.x * 8.1 + t * 0.19) * 0.022;
    float bot2 = 0.45 + wave2;
    float h2 = 0.31 + 0.08 * cos(uv.x * 7.0 - t * 0.35);
    float n2 = fbm3(float2(uv.x * 6.2 - t * 0.06, uv.y * 1.6 + t * 0.03));
    float band2 = smoothstep(bot2, bot2 - 0.05, uv.y) * smoothstep(bot2 - h2, bot2 - 0.04, uv.y);
    float streak2 = 0.55 + 0.45 * sin(uv.x * 22.0 + n2 * 5.0 - t * 0.38);
    float3 aur2 = lerp(c_cyan, c_vio, saturate((bot2 - uv.y) / max(0.01, h2)));
    col = 1.0 - (1.0 - col) * (1.0 - aur2 * band2 * streak2 * 0.55);

    // Horizon mist.
    float mist = smoothstep(0.68, 1.0, uv.y);
    col = lerp(col, float3(0.012, 0.03, 0.075) + float3(0.02, 0.08, 0.09) * (1.0 - mist), mist * 0.65);

    // Mountain ridge silhouette.
    float ridge = 0.855
        + sin(uv.x * 6.9) * 0.030
        + sin(uv.x * 19.5 + 1.1) * 0.016
        + (value_noise(float2(uv.x * 38.0, 2.5)) - 0.5) * 0.022;
    float m_mask = smoothstep(ridge - 0.003, ridge + 0.003, uv.y);
    float3 ridge_col = lerp(float3(0.020, 0.039, 0.094), float3(0.008, 0.016, 0.039), saturate((uv.y - ridge) / 0.16));
    col = lerp(col, ridge_col, m_mask);

    return float4(saturate(col), 1.0);
}

// --- 2. Liquid Plasma ---
float4 ps_liquid_plasma(VSOut i) : SV_TARGET
{
    float t = time_res_scale.x;
    float2 uv = i.uv;
    float aspect = max(0.5, time_res_scale.y / max(1.0, time_res_scale.z));

    float3 col = lerp(float3(0.024, 0.031, 0.102), float3(0.051, 0.035, 0.141), uv.x * 0.5 + uv.y * 0.5);
    col = lerp(col, float3(0.016, 0.078, 0.129), smoothstep(0.45, 1.0, uv.y));

    float2 centers[5];
    centers[0] = float2(0.26 + sin(t * 0.22) * 0.24, 0.32 + cos(t * 0.17 + 1.2) * 0.22);
    centers[1] = float2(0.72 + sin(-t * 0.19 + 2.1) * 0.24, 0.36 + cos(t * 0.23 + 0.4) * 0.22);
    centers[2] = float2(0.50 + sin(t * 0.15 + 4.0) * 0.26, 0.68 + cos(-t * 0.21 + 2.7) * 0.19);
    centers[3] = float2(0.34 + sin(-t * 0.24 + 1.4) * 0.22, 0.64 + cos(-t * 0.14 + 3.5) * 0.22);
    centers[4] = float2(0.74 + sin(t * 0.21 + 5.1) * 0.20, 0.70 + cos(-t * 0.18 + 1.1) * 0.18);

    float3 colors[5];
    colors[0] = float3(0.486, 0.227, 0.929);
    colors[1] = float3(0.055, 0.647, 0.914);
    colors[2] = float3(0.078, 0.722, 0.651);
    colors[3] = float3(0.851, 0.275, 0.937);
    colors[4] = float3(0.220, 0.741, 0.973);

    float radii[5] = { 0.46, 0.44, 0.43, 0.38, 0.39 };

    [unroll]
    for (int k = 0; k < 5; k++)
    {
        float2 p = float2((uv.x - centers[k].x) * aspect, uv.y - centers[k].y);
        float d = length(p) / (radii[k] * (1.0 + 0.08 * sin(t * 0.65 + k * 1.4)));
        float falloff = exp(-d * d * 2.6) * 0.62;
        col = 1.0 - (1.0 - col) * (1.0 - colors[k] * falloff);
    }

    // Flowing iridescent silk ribbons.
    [unroll]
    for (int r = 0; r < 3; r++)
    {
        float rf = (float)r;
        float ry = 0.28 + rf * 0.22
            + sin(uv.x * 7.8 + t * (0.4 + rf * 0.14) + rf * 2.0) * 0.09
            + cos(uv.x * 12.5 - t * 0.25 + rf) * 0.04;
        float ribbon = exp(-pow((uv.y - ry) * 14.0, 2.0)) * 0.15;
        float3 rc = (r == 0) ? float3(0.133, 0.827, 0.933)
                  : (r == 1) ? float3(0.851, 0.275, 0.937)
                             : float3(0.176, 0.831, 0.749);
        col += rc * ribbon * sin(uv.x * 3.14159265);
    }

    // Soft vignette.
    float vd = length((uv - 0.5) * float2(1.2, 1.1));
    col *= lerp(1.0, 0.48, smoothstep(0.25, 0.95, vd));

    return float4(saturate(col), 1.0);
}

// --- 3. Cyber Horizon Grid ---
float4 ps_cyber_grid(VSOut i) : SV_TARGET
{
    float t = time_res_scale.x;
    float2 uv = i.uv;
    float aspect = max(0.5, time_res_scale.y / max(1.0, time_res_scale.z));
    float horizon = 0.54;
    float3 col = float3(0.0, 0.0, 0.0);

    if (uv.y < horizon)
    {
        float sy = uv.y / horizon;
        float3 sky = lerp(float3(0.024, 0.016, 0.078), float3(0.082, 0.035, 0.176), smoothstep(0.0, 0.45, sy));
        sky = lerp(sky, float3(0.188, 0.055, 0.310), smoothstep(0.42, 0.80, sy));
        sky = lerp(sky, float3(0.439, 0.102, 0.459), smoothstep(0.78, 1.0, sy));
        col = sky;

        // Stars.
        float st = star_layer(float2(uv.x * aspect, uv.y), 28.0, t, 0.90);
        col += float3(0.89, 0.91, 0.94) * st * (1.0 - sy * 0.8) * 0.78;

        // Sun glow halo & retro sliced disc.
        float2 sun_c = float2(0.5, horizon - 0.04);
        float2 sp = float2((uv.x - sun_c.x) * aspect, uv.y - sun_c.y);
        float sd = length(sp);
        float sun_r = 0.19;

        col += float3(0.957, 0.447, 0.714) * exp(-sd * sd * 14.0) * 0.55;
        col += float3(0.545, 0.361, 0.965) * exp(-sd * sd * 4.5) * 0.20;

        if (sd < sun_r)
        {
            float sun_u = saturate((uv.y - (sun_c.y - sun_r)) / (sun_r * 2.0));
            float3 sun_col = lerp(float3(0.996, 0.941, 0.541), float3(0.984, 0.573, 0.235), smoothstep(0.0, 0.36, sun_u));
            sun_col = lerp(sun_col, float3(0.925, 0.282, 0.600), smoothstep(0.32, 0.70, sun_u));
            sun_col = lerp(sun_col, float3(0.659, 0.333, 0.969), smoothstep(0.68, 1.0, sun_u));

            // Horizontal retro scanline cutouts in lower half.
            float cut = 0.0;
            if (sun_u > 0.52)
            {
                float stripe_phase = frac((sun_u - 0.52) * 14.0);
                float thickness = saturate((sun_u - 0.52) * 1.15);
                cut = step(1.0 - thickness * 0.62, stripe_phase);
            }
            col = lerp(sun_col, float3(0.133, 0.039, 0.227), cut);
        }

        // Distant mountain silhouette along the horizon.
        float m_h = horizon - 0.015 - abs(sin(uv.x * 11.5)) * 0.045 - abs(cos(uv.x * 23.0 + 0.7)) * 0.025;
        float m_mask = smoothstep(m_h - 0.004, m_h + 0.003, uv.y);
        col = lerp(col, float3(0.043, 0.020, 0.094), m_mask);
    }
    else
    {
        // Perspective glowing ground grid.
        float fy = max(0.003, (uv.y - horizon) / (1.0 - horizon));
        float3 floor_col = lerp(float3(0.071, 0.024, 0.141), float3(0.016, 0.008, 0.039), smoothstep(0.0, 0.85, fy));

        float pz = 1.0 / fy;
        float px = (uv.x - 0.5) * aspect * pz * 1.45;
        float gz = pz + t * 2.1;

        float gx_dist = abs(frac(px + 0.5) - 0.5);
        float gz_dist = abs(frac(gz + 0.5) - 0.5);

        float line_w = 0.045 + 0.025 * (1.0 - fy);
        float vx = smoothstep(line_w, 0.0, gx_dist);
        float hz = smoothstep(line_w, 0.0, gz_dist);
        float fade = smoothstep(0.0, 0.16, fy);

        float3 v_col = lerp(float3(0.957, 0.447, 0.714), float3(0.133, 0.827, 0.933), smoothstep(0.1, 0.7, fy));
        float3 h_col = float3(0.925, 0.282, 0.600);
        floor_col += v_col * vx * fade * 0.85;
        floor_col += h_col * hz * fade * 0.78;
        col = floor_col;
    }

    // Glowing horizon seam haze.
    float seam = exp(-pow((uv.y - horizon) * 26.0, 2.0));
    col += lerp(float3(0.957, 0.447, 0.714), float3(0.133, 0.827, 0.933), smoothstep(horizon - 0.02, horizon + 0.03, uv.y)) * seam * 0.62;

    return float4(saturate(col), 1.0);
}

// --- 4. Constellation Drift ---
float4 ps_constellation(VSOut i) : SV_TARGET
{
    float t = time_res_scale.x;
    float2 uv = i.uv;
    float aspect = max(0.5, time_res_scale.y / max(1.0, time_res_scale.z));
    float2 p = float2((uv.x - 0.5) * aspect, uv.y - 0.46);
    float d = length(p);

    // Deep obsidian-indigo radial backdrop.
    float3 col = lerp(float3(0.059, 0.090, 0.165), float3(0.035, 0.059, 0.125), smoothstep(0.05, 0.52, d));
    col = lerp(col, float3(0.012, 0.020, 0.047), smoothstep(0.42, 0.95, d));

    // Soft drifting nebula washes.
    float2 n1c = float2(0.28 + sin(t * 0.12) * 0.06, 0.34 + cos(t * 0.11) * 0.05);
    float2 n2c = float2(0.74 + cos(t * 0.09) * 0.06, 0.64 + sin(t * 0.13) * 0.05);
    float n1 = exp(-dot((uv - n1c) * float2(aspect, 1.0), (uv - n1c) * float2(aspect, 1.0)) * 4.5);
    float n2 = exp(-dot((uv - n2c) * float2(aspect, 1.0), (uv - n2c) * float2(aspect, 1.0)) * 5.0);
    col += float3(0.231, 0.510, 0.965) * n1 * 0.15;
    col += float3(0.545, 0.361, 0.965) * n2 * 0.14;

    // Multi-depth drifting stars.
    float2 drift1 = float2(t * 0.006, -t * 0.003);
    float2 drift2 = float2(-t * 0.011, t * 0.005);
    float2 p1 = float2(uv.x * aspect, uv.y) + drift1;
    float2 p2 = float2(uv.x * aspect, uv.y) + drift2;

    float st_far = star_layer(p1, 22.0, t, 0.87);
    float st_mid = star_layer(p2, 11.5, t * 0.9, 0.78);
    float st_near = star_layer(p1 + float2(2.3, 4.1), 6.5, t * 1.1, 0.72);

    col += float3(0.77, 0.71, 0.99) * st_far * 0.55;
    col += float3(0.49, 0.83, 0.99) * st_mid * 0.80;
    col += float3(0.88, 0.95, 1.00) * st_near * 0.95;

    // Delicate procedural constellation web filaments.
    float2 g = p2 * 5.2;
    float2 id = floor(g);
    float2 f = frac(g);
    float2 p_cur = float2(hash21(id), hash21(id + 13.7)) * 0.65 + 0.175;
    float2 p_r = float2(hash21(id + float2(1.0, 0.0)), hash21(id + float2(1.0, 0.0) + 13.7)) * 0.65 + 0.175 + float2(1.0, 0.0);
    float2 p_u = float2(hash21(id + float2(0.0, 1.0)), hash21(id + float2(0.0, 1.0) + 13.7)) * 0.65 + 0.175 + float2(0.0, 1.0);

    float2 e1 = p_r - p_cur;
    float h1 = saturate(dot(f - p_cur, e1) / max(0.0001, dot(e1, e1)));
    float d1 = length((f - p_cur) - e1 * h1);

    float2 e2 = p_u - p_cur;
    float h2 = saturate(dot(f - p_cur, e2) / max(0.0001, dot(e2, e2)));
    float d2 = length((f - p_cur) - e2 * h2);

    float line_m = smoothstep(0.015, 0.002, min(d1, d2)) * smoothstep(0.55, 0.1, length(f - p_cur));
    float node_m = smoothstep(0.065, 0.010, length(f - p_cur));
    col += float3(0.576, 0.773, 0.992) * line_m * 0.22;
    col += float3(0.95, 0.98, 1.00) * node_m * (0.55 + 0.45 * sin(t * 1.4 + hash21(id) * 6.28));

    return float4(saturate(col), 1.0);
}

// --- 5. Textured Image (Cover / Contain / Fill + Optional GPU Ken Burns) ---
float4 ps_image(VSOut i) : SV_TARGET
{
    float2 uv = i.uv;

    // Optional smooth Ken Burns zoom/pan in GPU space.
    if (time_res_scale.w > 0.5)
    {
        float t = time_res_scale.x;
        float zoom = 1.05 + 0.055 * sin(t * 0.11);
        float2 pan = float2(sin(t * 0.085) * 0.022, cos(t * 0.072) * 0.016);
        uv = (uv - 0.5) / zoom + 0.5 + pan;
    }

    uv = uv * uv_rect.xy + uv_rect.zw;

    // Black bars outside [0,1] for Contain mode.
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0)
    {
        return float4(0.0, 0.0, 0.0, 1.0);
    }
    return float4(imgTex.Sample(imgSamp, uv).rgb, 1.0);
}
