#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod icon;
mod lottery;

use dioxus::desktop::{tao::dpi::LogicalSize, Config, WindowBuilder};
use dioxus::prelude::*;
use lottery::{
    BallColorTheme, BallPalette, CircularDrum, ColumnChamber, DrawSpeed, EphemeralTicket, GameMode,
};
use std::time::Duration;

const STYLES_CSS: &str = include_str!("styles.css");
const APP_ICON_SVG: &str = include_str!("../assets/icon.svg");

fn main() {
    LaunchBuilder::new()
        .with_cfg(desktop! {
            Config::new()
                .with_menu(None)
                .with_window(
                    WindowBuilder::new()
                        .with_title("体彩风动乒乓球选号机 · 大乐透 & 七星彩（一次性无痕版）")
                        .with_window_icon(icon::build_window_icon())
                        .with_inner_size(LogicalSize::new(1200.0, 800.0))
                        .with_min_inner_size(LogicalSize::new(980.0, 680.0))
                        .with_resizable(true)
                )
        })
        .launch(App);
}

#[component]
fn App() -> Element {
    // 核心交互状态（全部仅驻留内存，关闭窗口即刻释放，不写任何本地文件）
    let mut game_mode = use_signal(|| GameMode::DaLeTou);
    let mut color_theme = use_signal(|| BallColorTheme::StudioReal);
    let mut draw_speed = use_signal(|| DrawSpeed::Realistic);
    let mut sort_dlt_rack = use_signal(|| true);

    // 摇奖运行控制令牌与状态提示
    let mut is_drawing = use_signal(|| false);
    let mut run_token = use_signal(|| 0_u64);
    let mut settle_ticks = use_signal(|| 0_u32);
    let mut status_text = use_signal(|| "待机中 · 点击下方按钮启动高压鼓风摇球".to_string());
    let toast_msg = use_signal(|| Option::<String>::None);

    // 临时内存选号单（关闭即焚）
    let mut next_ticket_id = use_signal(|| 1_usize);
    let mut session_slip = use_signal(Vec::<EphemeralTicket>::new);

    // 大乐透前后区双球仓（前区直径 268px / R=134，后区直径 216px / R=108）
    let mut dlt_front_drum = use_signal(|| CircularDrum::new(35, 134.0, 14.0));
    let mut dlt_back_drum = use_signal(|| CircularDrum::new(12, 108.0, 16.0));

    // 七星彩 7 立柱风动仓
    let mut qxc_columns = use_signal(|| {
        (0..7)
            .map(ColumnChamber::new)
            .collect::<Vec<ColumnChamber>>()
    });

    // 全局物理帧驱动器（仅在鼓风开启或余波回落帧 > 0 时更新，静止待机零开销）
    use_hook(move || {
        spawn(async move {
            let mut ticker = tokio::time::interval(Duration::from_millis(32));
            loop {
                ticker.tick().await;

                let mode = *game_mode.read();
                let remaining_settle = *settle_ticks.read();

                match mode {
                    GameMode::DaLeTou => {
                        let f_active = {
                            let d = dlt_front_drum.read();
                            d.blowing || d.balls.iter().any(|b| b.suction_progress.is_some())
                        };
                        let b_active = {
                            let d = dlt_back_drum.read();
                            d.blowing || d.balls.iter().any(|b| b.suction_progress.is_some())
                        };

                        if f_active || b_active || remaining_settle > 0 {
                            dlt_front_drum.write().step_physics();
                            dlt_back_drum.write().step_physics();
                            if !f_active && !b_active && remaining_settle > 0 {
                                settle_ticks.set(remaining_settle - 1);
                            }
                        }
                    }
                    GameMode::QiXingCai => {
                        let any_active = {
                            let cols = qxc_columns.read();
                            cols.iter().any(|c| {
                                c.blowing || c.balls.iter().any(|b| b.suction_progress.is_some())
                            })
                        };

                        if any_active || remaining_settle > 0 {
                            let mut cols = qxc_columns.write();
                            for col in cols.iter_mut() {
                                col.step_physics();
                            }
                            drop(cols);
                            if !any_active && remaining_settle > 0 {
                                settle_ticks.set(remaining_settle - 1);
                            }
                        }
                    }
                }
            }
        });
    });

    // 复制文本到系统剪贴板（通过内存脚本写入剪贴板，不落盘）
    let copy_to_clipboard = move |content: String, tip: String| {
        let mut toast_sig = toast_msg;
        spawn(async move {
            let escaped = content.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n");
            let js = format!(
                r#"
                (async () => {{
                    try {{
                        await navigator.clipboard.writeText("{escaped}");
                    }} catch (_) {{
                        const ta = document.createElement("textarea");
                        ta.value = "{escaped}";
                        document.body.appendChild(ta);
                        ta.select();
                        document.execCommand("copy");
                        document.body.removeChild(ta);
                    }}
                }})();
                "#
            );
            let _ = document::eval(&js).await;
            toast_sig.set(Some(tip));
            tokio::time::sleep(Duration::from_millis(1800)).await;
            toast_sig.set(None);
        });
    };

    // 重置当前球仓到初始满球待机态
    let mut reset_chambers = move || {
        let token = *run_token.read() + 1;
        run_token.set(token);
        is_drawing.set(false);
        settle_ticks.set(20);
        dlt_front_drum.write().reset_balls(35);
        dlt_back_drum.write().reset_balls(12);
        {
            let mut cols = qxc_columns.write();
            for c in cols.iter_mut() {
                c.reset();
            }
        }
        status_text.set("球仓已归位 · 所有乒乓球已回落仓底".to_string());
    };

    // 启动真实感吹气搅拌出球流程
    let start_live_draw = move |_| {
        if *is_drawing.read() {
            // 正在摇奖时再次点击主按钮则紧急停机归位
            let token = *run_token.read() + 1;
            run_token.set(token);
            is_drawing.set(false);
            dlt_front_drum.write().blowing = false;
            dlt_back_drum.write().blowing = false;
            for c in qxc_columns.write().iter_mut() {
                c.blowing = false;
            }
            settle_ticks.set(45);
            status_text.set("已停止鼓风机 · 乒乓球自由回落".to_string());
            return;
        }

        let my_token = *run_token.read() + 1;
        run_token.set(my_token);
        is_drawing.set(true);

        let mode = *game_mode.read();
        let speed = *draw_speed.read();
        let ticket_id = *next_ticket_id.read();
        next_ticket_id.set(ticket_id + 1);

        spawn(async move {
            match mode {
                GameMode::DaLeTou => {
                    let ticket = EphemeralTicket::random_dlt(ticket_id);
                    let (front_seq, back_seq) = match &ticket {
                        EphemeralTicket::DaLeTou {
                            front_raw,
                            back_raw,
                            ..
                        } => (*front_raw, *back_raw),
                        _ => unreachable!(),
                    };

                    {
                        let mut f = dlt_front_drum.write();
                        f.reset_balls(35);
                        f.blowing = true;
                        let mut b = dlt_back_drum.write();
                        b.reset_balls(12);
                        b.blowing = true;
                    }
                    status_text.set("高压风机启动 · 前后区乒乓球气旋搅拌中...".to_string());

                    let mix_ms = match speed {
                        DrawSpeed::Realistic => 1150,
                        DrawSpeed::Fast => 280,
                    };
                    let step_ms = match speed {
                        DrawSpeed::Realistic => 650,
                        DrawSpeed::Fast => 165,
                    };

                    tokio::time::sleep(Duration::from_millis(mix_ms)).await;
                    if *run_token.read() != my_token {
                        return;
                    }

                    for (idx, &ball_num) in front_seq.iter().enumerate() {
                        status_text.set(format!(
                            "前区出球 ({}/5) · 正在吸入 {:02} 号乒乓球...",
                            idx + 1,
                            ball_num
                        ));
                        dlt_front_drum.write().begin_suction(ball_num);
                        tokio::time::sleep(Duration::from_millis(step_ms)).await;
                        if *run_token.read() != my_token {
                            return;
                        }
                    }

                    // 前区 5 球摇毕，前区停风自然落回仓底
                    dlt_front_drum.write().blowing = false;
                    settle_ticks.set(50);

                    for (idx, &ball_num) in back_seq.iter().enumerate() {
                        status_text.set(format!(
                            "后区出球 ({}/2) · 正在吸入 {:02} 号乒乓球...",
                            idx + 1,
                            ball_num
                        ));
                        dlt_back_drum.write().begin_suction(ball_num);
                        tokio::time::sleep(Duration::from_millis(step_ms)).await;
                        if *run_token.read() != my_token {
                            return;
                        }
                    }

                    tokio::time::sleep(Duration::from_millis(200)).await;
                    if *run_token.read() != my_token {
                        return;
                    }

                    dlt_back_drum.write().blowing = false;
                    settle_ticks.set(55);
                    is_drawing.set(false);
                    session_slip.write().insert(0, ticket);
                    status_text.set("本注大乐透摇奖完成 · 号码仅存内存，关闭即焚".to_string());
                }
                GameMode::QiXingCai => {
                    let ticket = EphemeralTicket::random_qxc(ticket_id);
                    let digits = match &ticket {
                        EphemeralTicket::QiXingCai { digits, .. } => *digits,
                        _ => unreachable!(),
                    };

                    {
                        let mut cols = qxc_columns.write();
                        for col in cols.iter_mut() {
                            col.reset();
                            col.blowing = true;
                        }
                    }
                    status_text.set("七立柱同步鼓风搅拌 · 75 颗乒乓球翻腾混合中...".to_string());

                    let mix_ms = match speed {
                        DrawSpeed::Realistic => 1050,
                        DrawSpeed::Fast => 250,
                    };
                    let step_ms = match speed {
                        DrawSpeed::Realistic => 520,
                        DrawSpeed::Fast => 135,
                    };

                    tokio::time::sleep(Duration::from_millis(mix_ms)).await;
                    if *run_token.read() != my_token {
                        return;
                    }

                    for (col_idx, &digit) in digits.iter().enumerate() {
                        let label = if col_idx == 6 {
                            "第7位特别号".to_string()
                        } else {
                            format!("第{}位", col_idx + 1)
                        };
                        status_text.set(format!("{}锁球中 · 顶杯捕获号码 {} ...", label, digit));
                        qxc_columns.write()[col_idx].begin_lock(digit);
                        settle_ticks.set(45);
                        tokio::time::sleep(Duration::from_millis(step_ms)).await;
                        if *run_token.read() != my_token {
                            return;
                        }
                    }

                    tokio::time::sleep(Duration::from_millis(220)).await;
                    if *run_token.read() != my_token {
                        return;
                    }

                    for col in qxc_columns.write().iter_mut() {
                        col.blowing = false;
                    }
                    settle_ticks.set(55);
                    is_drawing.set(false);
                    session_slip.write().insert(0, ticket);
                    status_text.set("本注七星彩摇奖完成 · 号码仅存内存，关闭即焚".to_string());
                }
            }
        });
    };

    // 瞬时快速摇出 N 注（1 注或 5 注）并同步更新球仓与展示架状态
    let mut instant_batch_draw = move |count: usize| {
        let my_token = *run_token.read() + 1;
        run_token.set(my_token);
        is_drawing.set(false);

        let mode = *game_mode.read();
        let mut last_ticket: Option<EphemeralTicket> = None;

        for _ in 0..count {
            let id = *next_ticket_id.read();
            next_ticket_id.set(id + 1);
            let t = match mode {
                GameMode::DaLeTou => EphemeralTicket::random_dlt(id),
                GameMode::QiXingCai => EphemeralTicket::random_qxc(id),
            };
            session_slip.write().insert(0, t.clone());
            last_ticket = Some(t);
        }

        if let Some(latest) = last_ticket {
            match latest {
                EphemeralTicket::DaLeTou {
                    front_raw,
                    back_raw,
                    ..
                } => {
                    let mut f = dlt_front_drum.write();
                    f.reset_balls(35);
                    for &num in &front_raw {
                        for b in &mut f.balls {
                            if b.number == num {
                                b.extracted = true;
                            } else {
                                b.vy -= 3.2;
                            }
                        }
                        f.drawn_balls.push(num);
                    }
                    let mut b_drum = dlt_back_drum.write();
                    b_drum.reset_balls(12);
                    for &num in &back_raw {
                        for b in &mut b_drum.balls {
                            if b.number == num {
                                b.extracted = true;
                            } else {
                                b.vy -= 3.2;
                            }
                        }
                        b_drum.drawn_balls.push(num);
                    }
                    settle_ticks.set(35);
                }
                EphemeralTicket::QiXingCai { digits, .. } => {
                    let mut cols = qxc_columns.write();
                    for (idx, col) in cols.iter_mut().enumerate() {
                        col.reset();
                        let target = digits[idx];
                        for b in &mut col.balls {
                            if b.number == target {
                                b.extracted = true;
                            } else {
                                b.vy -= 3.0;
                            }
                        }
                        col.locked_digit = Some(target);
                    }
                    settle_ticks.set(35);
                }
            }
        }

        status_text.set(format!(
            "已快选生成 {} 注 · 最新一注已同步至出球导轨",
            count
        ));
    };

    // 读取渲染所需的快照状态
    let current_mode = *game_mode.read();
    let current_theme = *color_theme.read();
    let current_speed = *draw_speed.read();
    let sort_rack = *sort_dlt_rack.read();
    let drawing_now = *is_drawing.read();

    rsx! {
        style { "{STYLES_CSS}" }

        div { class: "app-shell",
            // ==================== 顶部导航控制栏 ====================
            header { class: "top-bar",
                div { class: "brand-group",
                    div {
                        class: "brand-logo-svg",
                        dangerous_inner_html: "{APP_ICON_SVG}",
                    }
                    div { class: "brand-titles",
                        div { class: "brand-title", "体彩乒乓球风动选号机" }
                        div { class: "ephemeral-badge",
                            "🔒 一次性无痕内存模式 · 关闭窗口即刻清空"
                        }
                    }
                }

                // 玩法切换：超级大乐透 / 七星彩
                div { class: "mode-tabs",
                    button {
                        class: if current_mode == GameMode::DaLeTou { "mode-tab active-dlt" } else { "mode-tab" },
                        onclick: move |_| {
                            if *game_mode.read() != GameMode::DaLeTou {
                                game_mode.set(GameMode::DaLeTou);
                                reset_chambers();
                            }
                        },
                        "🔵 超级大乐透 (5+2)"
                    }
                    button {
                        class: if current_mode == GameMode::QiXingCai { "mode-tab active-qxc" } else { "mode-tab" },
                        onclick: move |_| {
                            if *game_mode.read() != GameMode::QiXingCai {
                                game_mode.set(GameMode::QiXingCai);
                                reset_chambers();
                            }
                        },
                        "🟣 七星彩 (6+1)"
                    }
                }

                // 球色与摇奖速度切换
                div { class: "top-options",
                    button {
                        class: if current_theme == BallColorTheme::StudioReal { "pill-toggle highlight" } else { "pill-toggle" },
                        onclick: move |_| {
                            let next = match *color_theme.read() {
                                BallColorTheme::StudioReal => BallColorTheme::Classic,
                                BallColorTheme::Classic => BallColorTheme::StudioReal,
                            };
                            color_theme.set(next);
                        },
                        if current_theme == BallColorTheme::StudioReal {
                            "🎨 球体：演播厅真球色"
                        } else {
                            "🎨 球体：经典票面色"
                        }
                    }

                    button {
                        class: if current_speed == DrawSpeed::Fast { "pill-toggle highlight" } else { "pill-toggle" },
                        onclick: move |_| {
                            let next = match *draw_speed.read() {
                                DrawSpeed::Realistic => DrawSpeed::Fast,
                                DrawSpeed::Fast => DrawSpeed::Realistic,
                            };
                            draw_speed.set(next);
                        },
                        if current_speed == DrawSpeed::Realistic {
                            "⏱️ 节奏：沉浸慢摇"
                        } else {
                            "⚡ 节奏：极速吹球"
                        }
                    }
                }
            }

            // ==================== 主舞台与右侧临时纸条 ====================
            div { class: "main-grid",
                // ---------- 左侧风动摇奖舞台 ----------
                section { class: "studio-stage",
                    div { class: "stage-header",
                        div { class: "rule-hint",
                            if current_mode == GameMode::DaLeTou {
                                "规则：前区 01-35 吹出 5 球（不重复） + 后区 01-12 吹出 2 球（不重复）"
                            } else {
                                "规则：第 1~6 位独立球仓各从 0-9 吹出 1 球 + 第 7 位球仓从 0-14 吹出 1 球"
                            }
                        }
                        div {
                            class: if drawing_now { "status-chip running" } else { "status-chip" },
                            "{status_text}"
                        }
                    }

                    // 摇奖机主体：根据模式切换 维纳斯双圆仓 / 托帕斯七立柱
                    if current_mode == GameMode::DaLeTou {
                        DaLeTouMachineView {
                            front_drum: dlt_front_drum.read().clone(),
                            back_drum: dlt_back_drum.read().clone(),
                            theme: current_theme,
                        }
                    } else {
                        QiXingCaiMachineView {
                            columns: qxc_columns.read().clone(),
                            theme: current_theme,
                        }
                    }

                    // 出球导轨展示架
                    if current_mode == GameMode::DaLeTou {
                        DaLeTouResultRack {
                            front_drawn: dlt_front_drum.read().drawn_balls.clone(),
                            back_drawn: dlt_back_drum.read().drawn_balls.clone(),
                            sort_ascending: sort_rack,
                            theme: current_theme,
                            on_toggle_sort: move |_| {
                                let cur = *sort_dlt_rack.read();
                                sort_dlt_rack.set(!cur);
                            },
                        }
                    } else {
                        QiXingCaiResultRack {
                            columns: qxc_columns.read().clone(),
                            theme: current_theme,
                        }
                    }

                    // 操作台按钮组
                    div { class: "action-console",
                        button {
                            class: if drawing_now { "btn-primary-draw stop-mode" } else { "btn-primary-draw" },
                            onclick: start_live_draw,
                            if drawing_now {
                                "⏹ 停止鼓风摇球"
                            } else {
                                "🌬️ 启动吹气摇号 (摇 1 注)"
                            }
                        }

                        button {
                            class: "btn-secondary",
                            onclick: move |_| instant_batch_draw(1),
                            "⚡ 秒摇 1 注"
                        }

                        button {
                            class: "btn-secondary",
                            onclick: move |_| instant_batch_draw(5),
                            "🎫 连摇 5 注 (一票五注)"
                        }

                        button {
                            class: "btn-secondary",
                            onclick: move |_| reset_chambers(),
                            "🔄 球仓归位"
                        }
                    }
                }

                // ---------- 右侧：本次打开临时选号单（关闭即焚） ----------
                aside { class: "slip-panel",
                    div { class: "slip-header",
                        div { class: "slip-title",
                            "🧾 临时选号纸条 ({session_slip.read().len()})"
                        }
                        div { class: "slip-actions",
                            if let Some(msg) = toast_msg.read().clone() {
                                span { class: "toast-tip", "{msg}" }
                            }
                            if !session_slip.read().is_empty() {
                                button {
                                    class: "btn-mini",
                                    onclick: move |_| {
                                        let all_lines = session_slip
                                            .read()
                                            .iter()
                                            .map(|t| t.format_plain())
                                            .collect::<Vec<_>>()
                                            .join("\n");
                                        copy_to_clipboard(all_lines, "已复制全部 ✓".to_string());
                                    },
                                    "复制全部"
                                }
                                button {
                                    class: "btn-mini danger",
                                    onclick: move |_| {
                                        session_slip.write().clear();
                                    },
                                    "清空"
                                }
                            }
                        }
                    }

                    div { class: "ephemeral-notice",
                        "一次性选号设计：此处仅在当前程序运行期间暂存，不保存任何文件或历史记录，右上角关闭程序后立即销毁。"
                    }

                    div { class: "slip-list",
                        if session_slip.read().is_empty() {
                            div { class: "slip-empty",
                                div { style: "font-size: 28px; opacity: 0.55;", "🎱" }
                                div { "暂无号码记录" }
                                div { style: "font-size: 11.5px;", "点击左侧「启动吹气摇号」或「连摇 5 注」体验仿真乒乓球选号" }
                            }
                        } else {
                            for ticket in session_slip.read().iter().cloned() {
                                SlipCardItem {
                                    key: "{ticket_id(&ticket)}",
                                    ticket: ticket.clone(),
                                    theme: current_theme,
                                    on_copy: move |text: String| {
                                        copy_to_clipboard(text, "已复制 ✓".to_string());
                                    },
                                    on_remove: move |remove_id: usize| {
                                        session_slip.write().retain(|item| ticket_id(item) != remove_id);
                                    },
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn ticket_id(t: &EphemeralTicket) -> usize {
    match t {
        EphemeralTicket::DaLeTou { id, .. } | EphemeralTicket::QiXingCai { id, .. } => *id,
    }
}

/// 大乐透维纳斯双圆仓物理渲染组件
#[component]
fn DaLeTouMachineView(
    front_drum: CircularDrum,
    back_drum: CircularDrum,
    theme: BallColorTheme,
) -> Element {
    let f_size = front_drum.drum_radius * 2.0;
    let f_ball_d = front_drum.ball_radius * 2.0;
    let f_remain = front_drum.balls.iter().filter(|b| !b.extracted).count();

    let b_size = back_drum.drum_radius * 2.0;
    let b_ball_d = back_drum.ball_radius * 2.0;
    let b_remain = back_drum.balls.iter().filter(|b| !b.extracted).count();

    rsx! {
        div { class: "dlt-machine-area",
            // 前区 35 球主仓
            div { class: "drum-unit",
                div { class: "drum-title-tag",
                    "前区球仓 (01-35) · 仓内余 {f_remain} 球"
                }
                div { class: "suction-funnel" }
                div {
                    class: if front_drum.blowing { "acrylic-drum blowing" } else { "acrylic-drum" },
                    style: "width: {f_size}px; height: {f_size}px;",
                    div { class: "drum-glare" }
                    if front_drum.blowing {
                        div { class: "air-stream" }
                    }
                    for ball in front_drum.balls.iter().filter(|b| !b.extracted) {
                        {
                            let palette = BallPalette::for_dlt_front(ball.number, theme);
                            // 扣除边框厚度使圆心精确居中
                            let cx = (front_drum.drum_radius - 4.0) + ball.x - front_drum.ball_radius;
                            let cy = (front_drum.drum_radius - 4.0) + ball.y - front_drum.ball_radius;
                            let needs_ul = ball.number == 6 || ball.number == 9;
                            rsx! {
                                div {
                                    key: "f-{ball.number}",
                                    class: "pingpong-ball",
                                    style: "
                                        width: {f_ball_d}px;
                                        height: {f_ball_d}px;
                                        left: {cx:.1}px;
                                        top: {cy:.1}px;
                                        transform: rotate({ball.angle:.1}deg);
                                        background: radial-gradient(circle at 30% 26%, {palette.bg_light} 0%, {palette.bg_main} 58%, {palette.bg_dark} 100%);
                                    ",
                                    div {
                                        class: if needs_ul { "pingpong-belly underline-num" } else { "pingpong-belly" },
                                        style: "background: {palette.ring_color}; color: {palette.text_color}; font-size: 10.5px;",
                                        "{ball.number:02}"
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "blower-base",
                    span { class: if front_drum.blowing { "led-dot on" } else { "led-dot" } }
                    if front_drum.blowing { "前区鼓风中" } else { "前区风机待命" }
                }
            }

            // 后区 12 球副仓
            div { class: "drum-unit",
                div { class: "drum-title-tag",
                    "后区球仓 (01-12) · 仓内余 {b_remain} 球"
                }
                div { class: "suction-funnel" }
                div {
                    class: if back_drum.blowing { "acrylic-drum blowing" } else { "acrylic-drum" },
                    style: "width: {b_size}px; height: {b_size}px;",
                    div { class: "drum-glare" }
                    if back_drum.blowing {
                        div { class: "air-stream" }
                    }
                    for ball in back_drum.balls.iter().filter(|b| !b.extracted) {
                        {
                            let palette = BallPalette::for_dlt_back(ball.number, theme);
                            let cx = (back_drum.drum_radius - 4.0) + ball.x - back_drum.ball_radius;
                            let cy = (back_drum.drum_radius - 4.0) + ball.y - back_drum.ball_radius;
                            let needs_ul = ball.number == 6 || ball.number == 9;
                            rsx! {
                                div {
                                    key: "b-{ball.number}",
                                    class: "pingpong-ball",
                                    style: "
                                        width: {b_ball_d}px;
                                        height: {b_ball_d}px;
                                        left: {cx:.1}px;
                                        top: {cy:.1}px;
                                        transform: rotate({ball.angle:.1}deg);
                                        background: radial-gradient(circle at 30% 26%, {palette.bg_light} 0%, {palette.bg_main} 58%, {palette.bg_dark} 100%);
                                    ",
                                    div {
                                        class: if needs_ul { "pingpong-belly underline-num" } else { "pingpong-belly" },
                                        style: "background: {palette.ring_color}; color: {palette.text_color}; font-size: 11.5px;",
                                        "{ball.number:02}"
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "blower-base",
                    span { class: if back_drum.blowing { "led-dot on" } else { "led-dot" } }
                    if back_drum.blowing { "后区鼓风中" } else { "后区风机待命" }
                }
            }
        }
    }
}

/// 七星彩 7 立柱吹气式摇奖机渲染组件
#[component]
fn QiXingCaiMachineView(columns: Vec<ColumnChamber>, theme: BallColorTheme) -> Element {
    rsx! {
        div { class: "qxc-machine-area",
            for col in columns.iter() {
                {
                    let is_special = col.col_index == 6;
                    let title = if is_special {
                        "第7位(0-14)".to_string()
                    } else {
                        format!("第{}位(0-9)", col.col_index + 1)
                    };
                    let ball_d = col.ball_radius * 2.0;
                    let palette = BallPalette::for_qxc(col.col_index, theme);
                    let tube_class = match (col.blowing, is_special) {
                        (true, _) => "qxc-tube blowing",
                        (false, true) => "qxc-tube special-col",
                        (false, false) => "qxc-tube",
                    };

                    rsx! {
                        div { key: "col-{col.col_index}", class: "qxc-column-wrap",
                            div {
                                class: if is_special { "qxc-pos-label special" } else { "qxc-pos-label" },
                                "{title}"
                            }

                            // 顶部透明锁球杯
                            div {
                                class: if col.locked_digit.is_some() { "qxc-lock-cup filled" } else { "qxc-lock-cup" },
                                if let Some(num) = col.locked_digit {
                                    div {
                                        class: "display-ball",
                                        style: "
                                            width: 38px;
                                            height: 38px;
                                            background: radial-gradient(circle at 30% 26%, {palette.bg_light} 0%, {palette.bg_main} 58%, {palette.bg_dark} 100%);
                                        ",
                                        div {
                                            class: if num == 6 || num == 9 { "display-ball-belly underline-num" } else { "display-ball-belly" },
                                            style: "width: 25px; height: 25px; font-size: 13px; background: {palette.ring_color}; color: {palette.text_color};",
                                            if is_special { "{num:02}" } else { "{num}" }
                                        }
                                    }
                                } else {
                                    span { class: "cup-placeholder", "?" }
                                }
                            }

                            // 竖直透明亚克力吹气柱
                            div {
                                class: "{tube_class}",
                                style: "width: {col.width}px; height: {col.height}px;",
                                if col.blowing {
                                    div { class: "air-stream", style: "width: 72%;" }
                                }
                                for ball in col.balls.iter().filter(|b| !b.extracted) {
                                    {
                                        let cx = (col.width * 0.5 - 2.5) + ball.x - col.ball_radius;
                                        let cy = (col.height * 0.5 - 2.5) + ball.y - col.ball_radius;
                                        let needs_ul = ball.number == 6 || ball.number == 9;
                                        rsx! {
                                            div {
                                                key: "c-{col.col_index}-{ball.number}",
                                                class: "pingpong-ball",
                                                style: "
                                                    width: {ball_d}px;
                                                    height: {ball_d}px;
                                                    left: {cx:.1}px;
                                                    top: {cy:.1}px;
                                                    transform: rotate({ball.angle:.1}deg);
                                                    background: radial-gradient(circle at 30% 26%, {palette.bg_light} 0%, {palette.bg_main} 58%, {palette.bg_dark} 100%);
                                                ",
                                                div {
                                                    class: if needs_ul { "pingpong-belly underline-num" } else { "pingpong-belly" },
                                                    style: "background: {palette.ring_color}; color: {palette.text_color}; font-size: 9.5px;",
                                                    if is_special { "{ball.number:02}" } else { "{ball.number}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            div { class: "blower-base", style: "width: 78px; height: 18px;",
                                span {
                                    class: if col.blowing {
                                        "led-dot on"
                                    } else if col.locked_digit.is_some() {
                                        "led-dot locked"
                                    } else {
                                        "led-dot"
                                    }
                                }
                                span { style: "font-size: 10px;",
                                    if col.blowing {
                                        "吹气"
                                    } else if col.locked_digit.is_some() {
                                        "已锁"
                                    } else {
                                        "待命"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// 大乐透底部出球导轨展示架
#[component]
fn DaLeTouResultRack(
    front_drawn: Vec<u8>,
    back_drawn: Vec<u8>,
    sort_ascending: bool,
    theme: BallColorTheme,
    on_toggle_sort: EventHandler<MouseEvent>,
) -> Element {
    let mut front_display = front_drawn.clone();
    let mut back_display = back_drawn.clone();
    if sort_ascending {
        front_display.sort_unstable();
        back_display.sort_unstable();
    }

    rsx! {
        div { class: "result-rack",
            div { class: "rack-left",
                div { class: "rack-title", "出球展示导轨（前区 5 + 后区 2）" }
                button {
                    class: "sort-switch",
                    onclick: move |evt| on_toggle_sort.call(evt),
                    if sort_ascending {
                        "当前：按升序排列 ⇄"
                    } else {
                        "当前：按出球顺序 ⇄"
                    }
                }
            }

            div { class: "rack-balls",
                for slot_idx in 0..5 {
                    div { key: "rf-{slot_idx}", class: "rack-slot",
                        if let Some(&num) = front_display.get(slot_idx) {
                            {
                                let p = BallPalette::for_dlt_front(num, theme);
                                rsx! {
                                    div {
                                        key: "rf-ball-{num}",
                                        class: "display-ball",
                                        style: "background: radial-gradient(circle at 30% 26%, {p.bg_light} 0%, {p.bg_main} 58%, {p.bg_dark} 100%);",
                                        div {
                                            class: if num == 6 || num == 9 { "display-ball-belly underline-num" } else { "display-ball-belly" },
                                            style: "background: {p.ring_color}; color: {p.text_color};",
                                            "{num:02}"
                                        }
                                    }
                                }
                            }
                        } else {
                            span { class: "rack-slot-hint", "前{slot_idx + 1}" }
                        }
                    }
                }

                span { class: "zone-divider", "+" }

                for slot_idx in 0..2 {
                    div { key: "rb-{slot_idx}", class: "rack-slot",
                        if let Some(&num) = back_display.get(slot_idx) {
                            {
                                let p = BallPalette::for_dlt_back(num, theme);
                                rsx! {
                                    div {
                                        key: "rb-ball-{num}",
                                        class: "display-ball",
                                        style: "background: radial-gradient(circle at 30% 26%, {p.bg_light} 0%, {p.bg_main} 58%, {p.bg_dark} 100%);",
                                        div {
                                            class: if num == 6 || num == 9 { "display-ball-belly underline-num" } else { "display-ball-belly" },
                                            style: "background: {p.ring_color}; color: {p.text_color};",
                                            "{num:02}"
                                        }
                                    }
                                }
                            }
                        } else {
                            span { class: "rack-slot-hint", "后{slot_idx + 1}" }
                        }
                    }
                }
            }
        }
    }
}

/// 七星彩底部出球导轨展示架
#[component]
fn QiXingCaiResultRack(columns: Vec<ColumnChamber>, theme: BallColorTheme) -> Element {
    rsx! {
        div { class: "result-rack",
            div { class: "rack-left",
                div { class: "rack-title", "七星彩出球导轨（按位对号）" }
                div { style: "font-size: 11px; color: #64748b;", "前6位 0-9 · 第7位 0-14" }
            }

            div { class: "rack-balls",
                for idx in 0..6 {
                    div { key: "rq-{idx}", class: "rack-slot",
                        if let Some(num) = columns.get(idx).and_then(|c| c.locked_digit) {
                            {
                                let p = BallPalette::for_qxc(idx, theme);
                                rsx! {
                                    div {
                                        key: "rq-ball-{idx}-{num}",
                                        class: "display-ball",
                                        style: "background: radial-gradient(circle at 30% 26%, {p.bg_light} 0%, {p.bg_main} 58%, {p.bg_dark} 100%);",
                                        div {
                                            class: if num == 6 || num == 9 { "display-ball-belly underline-num" } else { "display-ball-belly" },
                                            style: "background: {p.ring_color}; color: {p.text_color};",
                                            "{num}"
                                        }
                                    }
                                }
                            }
                        } else {
                            span { class: "rack-slot-hint", "{idx + 1}位" }
                        }
                    }
                }

                span { class: "zone-divider", "+" }

                div { class: "rack-slot",
                    if let Some(num) = columns.get(6).and_then(|c| c.locked_digit) {
                        {
                            let p = BallPalette::for_qxc(6, theme);
                            rsx! {
                                div {
                                    key: "rq-ball-6-{num}",
                                    class: "display-ball",
                                    style: "background: radial-gradient(circle at 30% 26%, {p.bg_light} 0%, {p.bg_main} 58%, {p.bg_dark} 100%);",
                                    div {
                                        class: if num == 6 || num == 9 { "display-ball-belly underline-num" } else { "display-ball-belly" },
                                        style: "background: {p.ring_color}; color: {p.text_color};",
                                        "{num:02}"
                                    }
                                }
                            }
                        }
                    } else {
                        span { class: "rack-slot-hint", "特" }
                    }
                }
            }
        }
    }
}

/// 右侧内存纸条单注卡片
#[component]
fn SlipCardItem(
    ticket: EphemeralTicket,
    theme: BallColorTheme,
    on_copy: EventHandler<String>,
    on_remove: EventHandler<usize>,
) -> Element {
    let id = ticket_id(&ticket);
    let plain_str = ticket.format_plain();

    rsx! {
        div { class: "slip-card",
            div { class: "slip-card-top",
                match &ticket {
                    EphemeralTicket::DaLeTou { .. } => rsx! {
                        span { class: "slip-tag-dlt", "#{id:02} · 超级大乐透" }
                    },
                    EphemeralTicket::QiXingCai { .. } => rsx! {
                        span { class: "slip-tag-qxc", "#{id:02} · 七星彩" }
                    },
                }

                div { style: "display: flex; gap: 5px;",
                    button {
                        class: "btn-mini",
                        style: "padding: 2px 7px; font-size: 10.5px;",
                        onclick: move |_| on_copy.call(plain_str.clone()),
                        "复制"
                    }
                    button {
                        class: "btn-mini danger",
                        style: "padding: 2px 6px; font-size: 10.5px;",
                        onclick: move |_| on_remove.call(id),
                        "×"
                    }
                }
            }

            div { class: "slip-balls-row",
                match &ticket {
                    EphemeralTicket::DaLeTou {
                        front_sorted,
                        back_sorted,
                        ..
                    } => rsx! {
                        for &n in front_sorted.iter() {
                            {
                                let p = BallPalette::for_dlt_front(n, theme);
                                rsx! {
                                    div {
                                        class: "mini-ball",
                                        style: "background: radial-gradient(circle at 30% 26%, {p.bg_light} 0%, {p.bg_main} 60%, {p.bg_dark} 100%);",
                                        div {
                                            class: "mini-ball-belly",
                                            style: "background: {p.ring_color}; color: {p.text_color};",
                                            "{n:02}"
                                        }
                                    }
                                }
                            }
                        }
                        span { class: "mini-plus", "+" }
                        for &n in back_sorted.iter() {
                            {
                                let p = BallPalette::for_dlt_back(n, theme);
                                rsx! {
                                    div {
                                        class: "mini-ball",
                                        style: "background: radial-gradient(circle at 30% 26%, {p.bg_light} 0%, {p.bg_main} 60%, {p.bg_dark} 100%);",
                                        div {
                                            class: "mini-ball-belly",
                                            style: "background: {p.ring_color}; color: {p.text_color};",
                                            "{n:02}"
                                        }
                                    }
                                }
                            }
                        }
                    },
                    EphemeralTicket::QiXingCai { digits, .. } => rsx! {
                        for (idx, &d) in digits.iter().enumerate() {
                            if idx == 6 {
                                span { class: "mini-plus", "+" }
                            }
                            {
                                let p = BallPalette::for_qxc(idx, theme);
                                rsx! {
                                    div {
                                        class: "mini-ball",
                                        style: "background: radial-gradient(circle at 30% 26%, {p.bg_light} 0%, {p.bg_main} 60%, {p.bg_dark} 100%);",
                                        div {
                                            class: "mini-ball-belly",
                                            style: "background: {p.ring_color}; color: {p.text_color};",
                                            if idx == 6 { "{d:02}" } else { "{d}" }
                                        }
                                    }
                                }
                            }
                        }
                    },
                }
            }
        }
    }
}
