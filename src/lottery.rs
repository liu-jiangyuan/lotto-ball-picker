use rand::seq::SliceRandom;
use rand::Rng;

/// 玩法模式
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameMode {
    /// 超级大乐透：前区 01-35 选 5 + 后区 01-12 选 2
    DaLeTou,
    /// 七星彩：前六位各 0-9 选 1 + 第七位 0-14 选 1
    QiXingCai,
}

/// 乒乓球配色方案
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BallColorTheme {
    /// 经典票面配色（大乐透蓝+黄，七星彩红橙+金蓝）
    Classic,
    /// 演播厅“维纳斯/托帕斯”真实摇奖机泡沫球配色
    StudioReal,
}

/// 摇奖速度模式
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DrawSpeed {
    /// 沉浸式吹气慢摇
    Realistic,
    /// 极速出球
    Fast,
}

/// 单颗乒乓球的色彩样式描述
#[derive(Clone, Copy, Debug)]
pub struct BallPalette {
    pub bg_light: &'static str,
    pub bg_main: &'static str,
    pub bg_dark: &'static str,
    pub text_color: &'static str,
    pub ring_color: &'static str,
}

impl BallPalette {
    pub fn for_dlt_front(num: u8, theme: BallColorTheme) -> Self {
        match theme {
            BallColorTheme::Classic => Self {
                bg_light: "#60a5fa",
                bg_main: "#2563eb",
                bg_dark: "#1e3a8a",
                text_color: "#0f172a",
                ring_color: "rgba(255,255,255,0.92)",
            },
            // 体彩演播厅前区五色段：01-07蓝, 08-14黑, 15-21红, 22-28黄, 29-35绿
            BallColorTheme::StudioReal => match num {
                1..=7 => Self {
                    bg_light: "#60a5fa",
                    bg_main: "#2563eb",
                    bg_dark: "#1e3a8a",
                    text_color: "#0f172a",
                    ring_color: "rgba(255,255,255,0.94)",
                },
                8..=14 => Self {
                    bg_light: "#64748b",
                    bg_main: "#1e293b",
                    bg_dark: "#020617",
                    text_color: "#0f172a",
                    ring_color: "rgba(255,255,255,0.94)",
                },
                15..=21 => Self {
                    bg_light: "#f87171",
                    bg_main: "#dc2626",
                    bg_dark: "#7f1d1d",
                    text_color: "#111827",
                    ring_color: "rgba(255,255,255,0.94)",
                },
                22..=28 => Self {
                    bg_light: "#fde047",
                    bg_main: "#eab308",
                    bg_dark: "#854d0e",
                    text_color: "#111827",
                    ring_color: "rgba(255,255,255,0.94)",
                },
                _ => Self {
                    bg_light: "#4ade80",
                    bg_main: "#16a34a",
                    bg_dark: "#14532d",
                    text_color: "#0f172a",
                    ring_color: "rgba(255,255,255,0.94)",
                },
            },
        }
    }

    pub fn for_dlt_back(_num: u8, theme: BallColorTheme) -> Self {
        match theme {
            BallColorTheme::Classic => Self {
                bg_light: "#fde047",
                bg_main: "#f59e0b",
                bg_dark: "#b45309",
                text_color: "#1e293b",
                ring_color: "rgba(255,255,255,0.94)",
            },
            // 体彩演播厅后区 01-12 为纯白乒乓球黑字
            BallColorTheme::StudioReal => Self {
                bg_light: "#ffffff",
                bg_main: "#f1f5f9",
                bg_dark: "#94a3b8",
                text_color: "#0f172a",
                ring_color: "rgba(255,255,255,0.98)",
            },
        }
    }

    pub fn for_qxc(col_idx: usize, theme: BallColorTheme) -> Self {
        let is_special = col_idx == 6;
        match (theme, is_special) {
            (BallColorTheme::Classic, false) => Self {
                bg_light: "#fb7185",
                bg_main: "#e11d48",
                bg_dark: "#881337",
                text_color: "#0f172a",
                ring_color: "rgba(255,255,255,0.94)",
            },
            (BallColorTheme::Classic, true) => Self {
                bg_light: "#c084fc",
                bg_main: "#9333ea",
                bg_dark: "#581c87",
                text_color: "#0f172a",
                ring_color: "rgba(255,255,255,0.94)",
            },
            (BallColorTheme::StudioReal, false) => Self {
                bg_light: "#fffbeb",
                bg_main: "#fde68a",
                bg_dark: "#d97706",
                text_color: "#0f172a",
                ring_color: "rgba(255,255,255,0.96)",
            },
            (BallColorTheme::StudioReal, true) => Self {
                bg_light: "#fb923c",
                bg_main: "#ea580c",
                bg_dark: "#7c2d12",
                text_color: "#0f172a",
                ring_color: "rgba(255,255,255,0.95)",
            },
        }
    }
}

/// 内存中的单注临时结果（不落盘，关闭程序即消失）
#[derive(Clone, Debug, PartialEq)]
pub enum EphemeralTicket {
    DaLeTou {
        id: usize,
        /// 按摇出先后顺序的前区 5 球
        front_raw: [u8; 5],
        /// 升序排列的前区 5 球
        front_sorted: [u8; 5],
        /// 按摇出先后顺序的后区 2 球
        back_raw: [u8; 2],
        /// 升序排列的后区 2 球
        back_sorted: [u8; 2],
    },
    QiXingCai {
        id: usize,
        /// 前 6 位 (0..=9) + 第 7 位 (0..=14)
        digits: [u8; 7],
    },
}

impl EphemeralTicket {
    /// 生成一注完全均匀随机的大乐透号码
    pub fn random_dlt(id: usize) -> Self {
        let mut rng = rand::rng();
        let mut front_pool: Vec<u8> = (1..=35).collect();
        front_pool.shuffle(&mut rng);
        let front_raw = [
            front_pool[0],
            front_pool[1],
            front_pool[2],
            front_pool[3],
            front_pool[4],
        ];
        let mut front_sorted = front_raw;
        front_sorted.sort_unstable();

        let mut back_pool: Vec<u8> = (1..=12).collect();
        back_pool.shuffle(&mut rng);
        let back_raw = [back_pool[0], back_pool[1]];
        let mut back_sorted = back_raw;
        back_sorted.sort_unstable();

        Self::DaLeTou {
            id,
            front_raw,
            front_sorted,
            back_raw,
            back_sorted,
        }
    }

    /// 生成一注完全均匀随机的七星彩号码
    pub fn random_qxc(id: usize) -> Self {
        let mut rng = rand::rng();
        let digits = [
            rng.random_range(0..=9),
            rng.random_range(0..=9),
            rng.random_range(0..=9),
            rng.random_range(0..=9),
            rng.random_range(0..=9),
            rng.random_range(0..=9),
            rng.random_range(0..=14),
        ];
        Self::QiXingCai { id, digits }
    }

    pub fn format_plain(&self) -> String {
        match self {
            Self::DaLeTou {
                front_sorted,
                back_sorted,
                ..
            } => format!(
                "{:02} {:02} {:02} {:02} {:02} + {:02} {:02}",
                front_sorted[0],
                front_sorted[1],
                front_sorted[2],
                front_sorted[3],
                front_sorted[4],
                back_sorted[0],
                back_sorted[1]
            ),
            Self::QiXingCai { digits, .. } => format!(
                "{} {} {} {} {} {} + {:02}",
                digits[0], digits[1], digits[2], digits[3], digits[4], digits[5], digits[6]
            ),
        }
    }
}

/// 2D 圆形摇奖球仓中的单颗物理乒乓球
#[derive(Clone, Debug, PartialEq)]
pub struct DrumBall {
    pub number: u8,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub angle: f64,
    pub spin: f64,
    /// 是否已被吸出至出球轨道
    pub extracted: bool,
    /// 正在被顶部出球阀吸出的过渡进度 (0.0..=1.0)
    pub suction_progress: Option<f64>,
}

/// 圆形风动式摇奖仓物理模拟器（用于大乐透前区 35 球仓、后区 12 球仓）
#[derive(Clone, Debug, PartialEq)]
pub struct CircularDrum {
    pub drum_radius: f64,
    pub ball_radius: f64,
    pub blowing: bool,
    pub balls: Vec<DrumBall>,
    pub drawn_balls: Vec<u8>,
}

impl CircularDrum {
    pub fn new(total_balls: u8, drum_radius: f64, ball_radius: f64) -> Self {
        let mut drum = Self {
            drum_radius,
            ball_radius,
            blowing: false,
            balls: Vec::with_capacity(total_balls as usize),
            drawn_balls: Vec::new(),
        };
        drum.reset_balls(total_balls);
        drum
    }

    pub fn reset_balls(&mut self, total_balls: u8) {
        self.blowing = false;
        self.drawn_balls.clear();
        self.balls.clear();

        let usable_r = self.drum_radius - self.ball_radius - 4.0;
        // 初始按蜂窝层叠在球仓下半部分并预跑若干步重力自然堆积
        for idx in 0..total_balls {
            let num = idx + 1;
            let row = (idx / 7) as f64;
            let col = (idx % 7) as f64 - 3.0;
            let jitter = ((idx % 2) as f64 - 0.5) * self.ball_radius * 0.7;
            let x = (col * self.ball_radius * 2.05 + jitter).clamp(-usable_r * 0.8, usable_r * 0.8);
            let y = (self.drum_radius * 0.48 - row * self.ball_radius * 1.85)
                .clamp(-usable_r * 0.7, usable_r * 0.85);

            self.balls.push(DrumBall {
                number: num,
                x,
                y,
                vx: 0.0,
                vy: 0.0,
                angle: ((idx as f64 * 23.0) % 50.0) - 25.0,
                spin: 0.0,
                extracted: false,
                suction_progress: None,
            });
        }

        // 预结算 45 步让乒乓球自然堆叠在圆弧仓底
        for _ in 0..45 {
            self.step_physics();
        }
    }

    /// 锁定某颗号码球开始向顶部导球口吸出
    pub fn begin_suction(&mut self, target_number: u8) {
        for b in &mut self.balls {
            if b.number == target_number && !b.extracted {
                b.suction_progress = Some(0.0);
                break;
            }
        }
    }

    /// 单步物理推进（约 30~33ms 一帧）
    pub fn step_physics(&mut self) {
        let mut rng = rand::rng();
        let max_dist = self.drum_radius - self.ball_radius - 3.0;
        let top_port_y = -max_dist;

        // 1. 外力（重力 + 底部高压喷嘴气流 + 环形涡流）与吸球动画
        for ball in &mut self.balls {
            if ball.extracted {
                continue;
            }

            if let Some(mut prog) = ball.suction_progress {
                prog += 0.22;
                if prog >= 1.0 {
                    ball.extracted = true;
                    ball.suction_progress = None;
                    if !self.drawn_balls.contains(&ball.number) {
                        self.drawn_balls.push(ball.number);
                    }
                    continue;
                } else {
                    // 平滑拉向顶部中央出球口 (0, top_port_y)
                    ball.x = ball.x * (1.0 - 0.38);
                    ball.y = ball.y + (top_port_y - ball.y) * 0.38;
                    ball.vx = 0.0;
                    ball.vy = 0.0;
                    ball.angle *= 0.65;
                    ball.suction_progress = Some(prog);
                    continue;
                }
            }

            if self.blowing {
                // 基础重力略轻，模拟轻质空心泡沫乒乓球悬浮感
                ball.vy += 0.62;

                // 底部中央高压风嘴向上猛吹
                let nozzle_half_width = self.drum_radius * 0.48;
                if ball.x.abs() < nozzle_half_width && ball.y > -self.drum_radius * 0.35 {
                    let center_factor = 1.0 - (ball.x.abs() / nozzle_half_width) * 0.55;
                    let height_factor =
                        ((ball.y + self.drum_radius) / (2.0 * self.drum_radius)).clamp(0.25, 1.2);
                    ball.vy -= (2.85 + rng.random_range(0.0..1.45)) * center_factor * height_factor;
                    ball.vx += rng.random_range(-1.55..1.55);
                }

                // 侧壁回流涡旋与随机湍流扰动，让所有球充分翻滚混合
                ball.vx += (-ball.y / self.drum_radius) * 0.36 + rng.random_range(-0.95..0.95);
                ball.vy += (ball.x / self.drum_radius) * 0.22 + rng.random_range(-0.75..0.75);

                // 限速防止穿模
                let speed_sq = ball.vx * ball.vx + ball.vy * ball.vy;
                let max_speed = 13.5;
                if speed_sq > max_speed * max_speed {
                    let s = max_speed / speed_sq.sqrt();
                    ball.vx *= s;
                    ball.vy *= s;
                }

                ball.spin = (ball.spin * 0.90 + ball.vx * 0.65).clamp(-18.0, 18.0);
                ball.angle = (ball.angle + ball.spin).rem_euclid(360.0);
                // 使号码面轻微摇摆但不过度倒置，方便肉眼看清滚动的号码
                if ball.angle > 180.0 {
                    ball.angle -= 360.0;
                }
                ball.angle = ball.angle.clamp(-42.0, 42.0);
            } else {
                // 鼓风关闭：自然落回仓底静止堆积
                ball.vy += 1.05;
                ball.vx *= 0.88;
                ball.vy *= 0.90;
                ball.angle *= 0.86;
            }

            ball.x += ball.vx;
            ball.y += ball.vy;
        }

        // 2. 乒乓球两两弹性碰撞消解（迭代 2 次保证堆叠紧实不重叠）
        let min_sep = self.ball_radius * 2.02;
        let min_sep_sq = min_sep * min_sep;
        let len = self.balls.len();

        for _ in 0..2 {
            for i in 0..len {
                if self.balls[i].extracted || self.balls[i].suction_progress.is_some() {
                    continue;
                }
                for j in (i + 1)..len {
                    if self.balls[j].extracted || self.balls[j].suction_progress.is_some() {
                        continue;
                    }
                    let dx = self.balls[j].x - self.balls[i].x;
                    let dy = self.balls[j].y - self.balls[i].y;
                    let dist_sq = dx * dx + dy * dy;
                    if dist_sq < min_sep_sq {
                        let dist = dist_sq.sqrt().max(0.001);
                        let nx = dx / dist;
                        let ny = dy / dist;
                        let overlap = (min_sep - dist) * 0.5;

                        self.balls[i].x -= nx * overlap;
                        self.balls[i].y -= ny * overlap;
                        self.balls[j].x += nx * overlap;
                        self.balls[j].y += ny * overlap;

                        let rvx = self.balls[j].vx - self.balls[i].vx;
                        let rvy = self.balls[j].vy - self.balls[i].vy;
                        let vel_along_normal = rvx * nx + rvy * ny;
                        if vel_along_normal < 0.0 {
                            let restitution = if self.blowing { 0.84 } else { 0.35 };
                            let impulse = -(1.0 + restitution) * vel_along_normal * 0.5;
                            self.balls[i].vx -= impulse * nx;
                            self.balls[i].vy -= impulse * ny;
                            self.balls[j].vx += impulse * nx;
                            self.balls[j].vy += impulse * ny;
                        }
                    }
                }
            }

            // 3. 圆形透明亚克力仓壁反弹约束
            for ball in &mut self.balls {
                if ball.extracted || ball.suction_progress.is_some() {
                    continue;
                }
                let dist_sq = ball.x * ball.x + ball.y * ball.y;
                if dist_sq > max_dist * max_dist {
                    let dist = dist_sq.sqrt();
                    let nx = ball.x / dist;
                    let ny = ball.y / dist;
                    ball.x = nx * max_dist;
                    ball.y = ny * max_dist;

                    let dot = ball.vx * nx + ball.vy * ny;
                    if dot > 0.0 {
                        let bounce = if self.blowing { 0.82 } else { 0.28 };
                        ball.vx -= (1.0 + bounce) * dot * nx;
                        ball.vy -= (1.0 + bounce) * dot * ny;
                    }
                }
            }
        }
    }
}

/// 七星彩单个立柱风动球仓（第 1~6 柱各含 0..=9 共 10 球，第 7 柱含 0..=14 共 15 球）
#[derive(Clone, Debug, PartialEq)]
pub struct ColumnChamber {
    pub col_index: usize,
    pub width: f64,
    pub height: f64,
    pub ball_radius: f64,
    pub blowing: bool,
    pub balls: Vec<DrumBall>,
    pub locked_digit: Option<u8>,
}

impl ColumnChamber {
    pub fn new(col_index: usize) -> Self {
        let max_num = if col_index == 6 { 14 } else { 9 };
        let ball_radius = if col_index == 6 { 11.5 } else { 12.5 };
        let mut col = Self {
            col_index,
            width: 86.0,
            height: 224.0,
            ball_radius,
            blowing: false,
            balls: Vec::with_capacity((max_num + 1) as usize),
            locked_digit: None,
        };
        col.reset();
        col
    }

    pub fn reset(&mut self) {
        self.blowing = false;
        self.locked_digit = None;
        self.balls.clear();
        let max_num: u8 = if self.col_index == 6 { 14 } else { 9 };
        let half_w = self.width * 0.5 - self.ball_radius - 4.0;
        let half_h = self.height * 0.5 - self.ball_radius - 4.0;

        for num in 0..=max_num {
            let row = (num / 3) as f64;
            let slot = (num % 3) as f64 - 1.0;
            let x = (slot * self.ball_radius * 1.9).clamp(-half_w, half_w);
            let y = (half_h - row * self.ball_radius * 1.85).clamp(-half_h, half_h);
            self.balls.push(DrumBall {
                number: num,
                x,
                y,
                vx: 0.0,
                vy: 0.0,
                angle: 0.0,
                spin: 0.0,
                extracted: false,
                suction_progress: None,
            });
        }

        for _ in 0..35 {
            self.step_physics();
        }
    }

    pub fn begin_lock(&mut self, digit: u8) {
        for b in &mut self.balls {
            if b.number == digit && !b.extracted {
                b.suction_progress = Some(0.0);
                break;
            }
        }
    }

    pub fn step_physics(&mut self) {
        let mut rng = rand::rng();
        let half_w = self.width * 0.5 - self.ball_radius - 4.0;
        let half_h = self.height * 0.5 - self.ball_radius - 4.0;
        let top_lock_y = -half_h;

        for ball in &mut self.balls {
            if ball.extracted {
                continue;
            }

            if let Some(mut prog) = ball.suction_progress {
                prog += 0.25;
                if prog >= 1.0 {
                    ball.extracted = true;
                    ball.suction_progress = None;
                    self.locked_digit = Some(ball.number);
                    // 该立柱完成锁球后自动停止鼓风，其余球自然回落仓底
                    self.blowing = false;
                    continue;
                } else {
                    ball.x *= 0.55;
                    ball.y += (top_lock_y - ball.y) * 0.42;
                    ball.vx = 0.0;
                    ball.vy = 0.0;
                    ball.angle *= 0.6;
                    ball.suction_progress = Some(prog);
                    continue;
                }
            }

            if self.blowing {
                ball.vy += 0.68;
                // 底部风口强力上吹与随机翻腾
                let height_ratio = ((ball.y + half_h) / (2.0 * half_h)).clamp(0.2, 1.25);
                ball.vy -= (2.45 + rng.random_range(0.0..1.55)) * height_ratio;
                ball.vx += rng.random_range(-1.75..1.75);

                ball.vx = ball.vx.clamp(-9.5, 9.5);
                ball.vy = ball.vy.clamp(-11.5, 11.5);
                ball.angle = (ball.angle + ball.vx * 1.4).clamp(-35.0, 35.0);
            } else {
                ball.vy += 1.1;
                ball.vx *= 0.84;
                ball.vy *= 0.88;
                ball.angle *= 0.82;
            }

            ball.x += ball.vx;
            ball.y += ball.vy;
        }

        let min_sep = self.ball_radius * 2.02;
        let min_sep_sq = min_sep * min_sep;
        let len = self.balls.len();

        for _ in 0..2 {
            for i in 0..len {
                if self.balls[i].extracted || self.balls[i].suction_progress.is_some() {
                    continue;
                }
                for j in (i + 1)..len {
                    if self.balls[j].extracted || self.balls[j].suction_progress.is_some() {
                        continue;
                    }
                    let dx = self.balls[j].x - self.balls[i].x;
                    let dy = self.balls[j].y - self.balls[i].y;
                    let dist_sq = dx * dx + dy * dy;
                    if dist_sq < min_sep_sq {
                        let dist = dist_sq.sqrt().max(0.001);
                        let nx = dx / dist;
                        let ny = dy / dist;
                        let overlap = (min_sep - dist) * 0.5;
                        self.balls[i].x -= nx * overlap;
                        self.balls[i].y -= ny * overlap;
                        self.balls[j].x += nx * overlap;
                        self.balls[j].y += ny * overlap;

                        let rvx = self.balls[j].vx - self.balls[i].vx;
                        let rvy = self.balls[j].vy - self.balls[i].vy;
                        let vn = rvx * nx + rvy * ny;
                        if vn < 0.0 {
                            let rest = if self.blowing { 0.82 } else { 0.30 };
                            let imp = -(1.0 + rest) * vn * 0.5;
                            self.balls[i].vx -= imp * nx;
                            self.balls[i].vy -= imp * ny;
                            self.balls[j].vx += imp * nx;
                            self.balls[j].vy += imp * ny;
                        }
                    }
                }
            }

            for ball in &mut self.balls {
                if ball.extracted || ball.suction_progress.is_some() {
                    continue;
                }
                if ball.x < -half_w {
                    ball.x = -half_w;
                    ball.vx = ball.vx.abs() * if self.blowing { 0.78 } else { 0.25 };
                } else if ball.x > half_w {
                    ball.x = half_w;
                    ball.vx = -ball.vx.abs() * if self.blowing { 0.78 } else { 0.25 };
                }

                if ball.y < -half_h {
                    ball.y = -half_h;
                    ball.vy = ball.vy.abs() * if self.blowing { 0.78 } else { 0.25 };
                } else if ball.y > half_h {
                    ball.y = half_h;
                    ball.vy = -ball.vy.abs() * if self.blowing { 0.75 } else { 0.22 };
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_daletou_rules_and_uniqueness() {
        for id in 0..500 {
            let ticket = EphemeralTicket::random_dlt(id);
            match ticket {
                EphemeralTicket::DaLeTou {
                    front_raw,
                    front_sorted,
                    back_raw,
                    back_sorted,
                    ..
                } => {
                    let front_set: HashSet<u8> = front_raw.iter().copied().collect();
                    assert_eq!(front_set.len(), 5, "前区必须摇出 5 个不重复号码");
                    for &n in &front_raw {
                        assert!((1..=35).contains(&n), "前区号码必须在 01..=35 之间");
                    }
                    assert!(front_sorted.windows(2).all(|w| w[0] < w[1]));

                    let back_set: HashSet<u8> = back_raw.iter().copied().collect();
                    assert_eq!(back_set.len(), 2, "后区必须摇出 2 个不重复号码");
                    for &n in &back_raw {
                        assert!((1..=12).contains(&n), "后区号码必须在 01..=12 之间");
                    }
                    assert!(back_sorted[0] < back_sorted[1]);
                }
                _ => panic!("expected DaLeTou"),
            }
        }
    }

    #[test]
    fn test_qixingcai_rules_and_ranges() {
        for id in 0..500 {
            let ticket = EphemeralTicket::random_qxc(id);
            match ticket {
                EphemeralTicket::QiXingCai { digits, .. } => {
                    for &d in &digits[0..6] {
                        assert!(d <= 9, "七星彩前六位必须在 0..=9 之间");
                    }
                    assert!(digits[6] <= 14, "七星彩第七位必须在 0..=14 之间");
                }
                _ => panic!("expected QiXingCai"),
            }
        }
    }

    #[test]
    fn test_drum_and_column_physics_suction() {
        let mut drum = CircularDrum::new(35, 134.0, 14.0);
        drum.blowing = true;
        for _ in 0..30 {
            drum.step_physics();
        }
        drum.begin_suction(18);
        for _ in 0..10 {
            drum.step_physics();
        }
        assert_eq!(drum.drawn_balls, vec![18]);
        assert_eq!(drum.balls.iter().filter(|b| !b.extracted).count(), 34);

        let mut col6 = ColumnChamber::new(6);
        assert_eq!(col6.balls.len(), 15);
        col6.blowing = true;
        col6.begin_lock(14);
        for _ in 0..10 {
            col6.step_physics();
        }
        assert_eq!(col6.locked_digit, Some(14));
        assert!(!col6.blowing);
    }
}

