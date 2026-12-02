use dioxus::desktop::tao::window::Icon;

/// 在内存中实时渲染 64x64 抗锯齿 3D 三星乒乓摇奖球窗口图标（零外部运行时文件依赖）
pub fn build_window_icon() -> Option<Icon> {
    let size = 64_u32;
    let rgba = render_pingpong_icon_rgba(size, 4);
    Icon::from_rgba(rgba, size, size).ok()
}

fn render_pingpong_icon_rgba(size: u32, n_sub: u32) -> Vec<u8> {
    let mut buf = vec![0u8; (size * size * 4) as usize];
    let inv_sub = 1.0 / (n_sub as f64);
    let size_f = size as f64;

    let cx = 0.50;
    let cy = 0.482;
    let radius = 0.440;

    let lx = -0.44_f64;
    let ly = -0.48_f64;
    let lz = (1.0 - lx * lx - ly * ly).sqrt();

    let bx = 0.08_f64;
    let by = -0.03_f64;
    let bz = (1.0 - bx * bx - by * by).sqrt();

    let seam_angle = -20.0_f64.to_radians();
    let snx = seam_angle.sin() * 0.36;
    let sny = seam_angle.cos();
    let snz = -0.26_f64;
    let sn_len = (snx * snx + sny * sny + snz * snz).sqrt();
    let (snx, sny, snz) = (snx / sn_len, sny / sn_len, snz / sn_len);

    let tilt = -9.0_f64.to_radians();
    let mut ux = bz;
    let mut uy = 0.0;
    let mut uz = -bx;
    let u_len = (ux * ux + uy * uy + uz * uz).sqrt();
    ux /= u_len;
    uy /= u_len;
    uz /= u_len;
    let vx = by * uz - bz * uy;
    let vy = bz * ux - bx * uz;
    let vz = bx * uy - by * ux;

    let (ct, st) = (tilt.cos(), tilt.sin());
    let tux = ux * ct - vx * st;
    let tuy = uy * ct - vy * st;
    let tuz = uz * ct - vz * st;
    let tvx = ux * st + vx * ct;
    let tvy = uy * st + vy * ct;
    let tvz = uz * st + vz * ct;

    for py in 0..size {
        for px in 0..size {
            let mut acc_r = 0.0;
            let mut acc_g = 0.0;
            let mut acc_b = 0.0;
            let mut acc_a = 0.0;

            for sy in 0..n_sub {
                for sx in 0..n_sub {
                    let u = (px as f64 + (sx as f64 + 0.5) * inv_sub) / size_f;
                    let v = (py as f64 + (sy as f64 + 0.5) * inv_sub) / size_f;

                    let sdx = (u - 0.50) / 0.37;
                    let sdy = (v - 0.90) / 0.062;
                    let s_dist = (sdx * sdx + sdy * sdy).sqrt();
                    let shadow_a = if s_dist < 1.0 {
                        let t = 1.0 - s_dist;
                        0.32 * t * t
                    } else {
                        0.0
                    };

                    let dx = (u - cx) / radius;
                    let dy = (v - cy) / radius;
                    let r2 = dx * dx + dy * dy;

                    if r2 <= 1.0 {
                        let nz = (1.0 - r2).sqrt();
                        let nx = dx;
                        let ny = dy;

                        let ndotl = (nx * lx + ny * ly + nz * lz).max(0.0);
                        let wrap_diffuse =
                            ((nx * lx + ny * ly + nz * lz) * 0.62 + 0.38).clamp(0.0, 1.0);

                        let (mut cr, mut cg, mut cb) = if wrap_diffuse < 0.48 {
                            let t = wrap_diffuse / 0.48;
                            (
                                lerp(196.0, 251.0, t),
                                lerp(72.0, 138.0, t),
                                lerp(12.0, 22.0, t),
                            )
                        } else {
                            let t = (wrap_diffuse - 0.48) / 0.52;
                            (
                                lerp(251.0, 255.0, t),
                                lerp(138.0, 204.0, t),
                                lerp(22.0, 74.0, t),
                            )
                        };

                        let signed_seam = nx * snx + ny * sny + nz * snz;
                        let seam_abs = signed_seam.abs();
                        let badge_dot = nx * bx + ny * by + nz * bz;
                        let badge_angle = badge_dot.clamp(-1.0, 1.0).acos();

                        if seam_abs < 0.036 && badge_angle > 0.53 {
                            if signed_seam > -0.010 && signed_seam < 0.012 {
                                let g =
                                    1.0 - ((signed_seam - 0.001).abs() / 0.011).clamp(0.0, 1.0);
                                cr = lerp(cr, 155.0, g * 0.42);
                                cg = lerp(cg, 52.0, g * 0.42);
                                cb = lerp(cb, 10.0, g * 0.42);
                            } else {
                                let h = 1.0 - (seam_abs / 0.036);
                                cr = lerp(cr, 255.0, h * 0.72);
                                cg = lerp(cg, 246.0, h * 0.72);
                                cb = lerp(cb, 226.0, h * 0.72);
                            }
                        }

                        let badge_outer = 0.545;
                        if badge_angle < badge_outer {
                            let edge_t = ((badge_outer - badge_angle) / 0.014).clamp(0.0, 1.0);
                            let mut p_r = 252.0;
                            let mut p_g = 253.0;
                            let mut p_b = 255.0;

                            if badge_angle > 0.462 && badge_angle < 0.500 {
                                let ring_c = 0.481;
                                let rt =
                                    (1.0 - ((badge_angle - ring_c).abs() / 0.019)).clamp(0.0, 1.0);
                                let s_rt = rt * rt * (3.0 - 2.0 * rt);
                                p_r = lerp(p_r, 37.0, s_rt * 0.94);
                                p_g = lerp(p_g, 99.0, s_rt * 0.94);
                                p_b = lerp(p_b, 235.0, s_rt * 0.94);
                            }

                            let lx_p = nx * tux + ny * tuy + nz * tuz;
                            let ly_p = nx * tvx + ny * tvy + nz * tvz;

                            let d_s1 = sdf_star5(lx_p + 0.125, ly_p + 0.245, 0.044);
                            let d_s2 = sdf_star5(lx_p, ly_p + 0.272, 0.050);
                            let d_s3 = sdf_star5(lx_p - 0.125, ly_p + 0.245, 0.044);
                            let d_stars = d_s1.min(d_s2).min(d_s3);
                            if d_stars < 0.006 {
                                let st_t = ((0.006 - d_stars) / 0.010).clamp(0.0, 1.0);
                                p_r = lerp(p_r, 225.0, st_t);
                                p_g = lerp(p_g, 29.0, st_t);
                                p_b = lerp(p_b, 72.0, st_t);
                            }

                            let d_zero = sdf_digit_0(lx_p + 0.148, ly_p - 0.032);
                            let d_eight = sdf_digit_8(lx_p - 0.142, ly_p - 0.032);
                            let d_bar = sdf_round_box(lx_p, ly_p - 0.275, 0.165, 0.022, 0.018);
                            let d_num = d_zero.min(d_eight);

                            if d_num < 0.007 {
                                let ink_t = ((0.007 - d_num) / 0.011).clamp(0.0, 1.0);
                                p_r = lerp(p_r, 15.0, ink_t);
                                p_g = lerp(p_g, 23.0, ink_t);
                                p_b = lerp(p_b, 42.0, ink_t);
                            } else if d_bar < 0.006 {
                                let bar_t = ((0.006 - d_bar) / 0.010).clamp(0.0, 1.0);
                                p_r = lerp(p_r, 37.0, bar_t * 0.9);
                                p_g = lerp(p_g, 99.0, bar_t * 0.9);
                                p_b = lerp(p_b, 235.0, bar_t * 0.9);
                            }

                            let patch_shade = 0.80 + 0.22 * wrap_diffuse;
                            cr = lerp(cr, (p_r * patch_shade).min(255.0), edge_t);
                            cg = lerp(cg, (p_g * patch_shade).min(255.0), edge_t);
                            cb = lerp(cb, (p_b * patch_shade).min(255.0), edge_t);
                        }

                        let hx = lx;
                        let hy = ly;
                        let hz = lz + 1.0;
                        let h_len = (hx * hx + hy * hy + hz * hz).sqrt();
                        let ndoth = ((nx * hx + ny * hy + nz * hz) / h_len).max(0.0);
                        let spec =
                            (ndoth.powf(24.0) * 0.36 + ndoth.powf(95.0) * 0.38) * ndotl.signum();
                        cr += (255.0 - cr) * spec.min(1.0);
                        cg += (255.0 - cg) * spec.min(1.0);
                        cb += (255.0 - cb) * spec.min(1.0);

                        let rim = 1.0 - nz;
                        let fresnel = rim.powf(3.0) * 0.26;
                        if nx + ny > 0.2 {
                            cr = lerp(cr, 255.0, fresnel * 0.45);
                            cg = lerp(cg, 236.0, fresnel * 0.55);
                            cb = lerp(cb, 195.0, fresnel * 0.65);
                        }
                        if nz < 0.16 {
                            let dark_edge = (0.16 - nz) / 0.16;
                            cr *= 1.0 - dark_edge * 0.26;
                            cg *= 1.0 - dark_edge * 0.26;
                            cb *= 1.0 - dark_edge * 0.26;
                        }

                        acc_r += cr;
                        acc_g += cg;
                        acc_b += cb;
                        acc_a += 1.0;
                    } else if shadow_a > 0.0 {
                        acc_r += 8.0 * shadow_a;
                        acc_g += 12.0 * shadow_a;
                        acc_b += 24.0 * shadow_a;
                        acc_a += shadow_a;
                    }
                }
            }

            let samples = (n_sub * n_sub) as f64;
            let final_a = (acc_a / samples).clamp(0.0, 1.0);
            let (final_r, final_g, final_b) = if acc_a > 1e-6 {
                (
                    (acc_r / acc_a).round().clamp(0.0, 255.0) as u8,
                    (acc_g / acc_a).round().clamp(0.0, 255.0) as u8,
                    (acc_b / acc_a).round().clamp(0.0, 255.0) as u8,
                )
            } else {
                (0, 0, 0)
            };

            let idx = ((py * size + px) * 4) as usize;
            buf[idx] = final_r;
            buf[idx + 1] = final_g;
            buf[idx + 2] = final_b;
            buf[idx + 3] = (final_a * 255.0).round() as u8;
        }
    }

    buf
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

fn sdf_digit_0(x: f64, y: f64) -> f64 {
    let half_h = 0.072;
    let radius = 0.088;
    let thickness = 0.036;
    let cy = y.clamp(-half_h, half_h);
    let dx = (x / 0.95).abs();
    let dy = (y - cy).abs();
    let dist = (dx * dx + dy * dy).sqrt();
    (dist - radius).abs() - thickness
}

fn sdf_digit_8(x: f64, y: f64) -> f64 {
    let d_top = {
        let rx = x / 1.04;
        let ry = y + 0.082;
        let r = (rx * rx + ry * ry).sqrt();
        (r - 0.076).abs() - 0.034
    };
    let d_bot = {
        let rx = x / 1.10;
        let ry = y - 0.084;
        let r = (rx * rx + ry * ry).sqrt();
        (r - 0.084).abs() - 0.035
    };
    d_top.min(d_bot)
}

fn sdf_round_box(x: f64, y: f64, hx: f64, hy: f64, r: f64) -> f64 {
    let qx = x.abs() - (hx - r);
    let qy = y.abs() - (hy - r);
    let out = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    out + qx.max(qy).min(0.0) - r
}

fn sdf_star5(px: f64, mut py: f64, r: f64) -> f64 {
    py = -py;
    let k1x = 0.809016994375_f64;
    let k1y = -0.587785252292_f64;
    let k2x = -k1x;
    let k2y = k1y;
    let rf = 0.42_f64;

    let mut x = px.abs();
    let mut y = py;

    let dot1 = 2.0 * (k1x * x + k1y * y).max(0.0);
    x -= dot1 * k1x;
    y -= dot1 * k1y;

    let dot2 = 2.0 * (k2x * x + k2y * y).max(0.0);
    x -= dot2 * k2x;
    y -= dot2 * k2y;

    x = x.abs();
    y -= r;

    let ba_x = rf * (-k1y) * r;
    let ba_y = (rf * k1x - 1.0) * r;

    let h = ((x * ba_x + y * ba_y) / (ba_x * ba_x + ba_y * ba_y)).clamp(0.0, 1.0);
    let dx = x - ba_x * h;
    let dy = y - ba_y * h;
    let sign = if y * ba_x - x * ba_y > 0.0 { 1.0 } else { -1.0 };
    (dx * dx + dy * dy).sqrt() * sign
}
