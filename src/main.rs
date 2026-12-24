use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum GameState {
    Menu,
    Playing,
    Shop,
    Jail,
}

#[derive(Clone, Copy, PartialEq)]
enum TrainKind {
    Ep2d,
    Ivolga,
    Lastochka,
    Sapsan,
}

impl TrainKind {
    fn name(&self) -> &'static str {
        match self {
            TrainKind::Ep2d => "ЭП2Д",
            TrainKind::Ivolga => "ИВОЛГА",
            TrainKind::Lastochka => "ЛАСТОЧКА",
            TrainKind::Sapsan => "САПСАН",
        }
    }

    fn speed(&self) -> f32 {
        match self {
            TrainKind::Ep2d => 260.0,
            TrainKind::Ivolga => 340.0,
            TrainKind::Lastochka => 450.0,
            TrainKind::Sapsan => 620.0,
        }
    }

    fn base_reward(&self) -> i32 {
        match self {
            TrainKind::Ep2d => 25,
            TrainKind::Ivolga => 40,
            TrainKind::Lastochka => 65,
            TrainKind::Sapsan => 110,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum GripSpot {
    Nose,
    Accordion,
    Roof,
    Wall,
}

impl GripSpot {
    fn label(&self) -> &'static str {
        match self {
            GripSpot::Nose => "НОС / СЦЕПКА",
            GripSpot::Accordion => "ГАРМОШКА",
            GripSpot::Roof => "КРЫША",
            GripSpot::Wall => "СТЕНА ВАГОНА",
        }
    }

    fn reward_mult(&self) -> f32 {
        match self {
            GripSpot::Nose => 1.0,
            GripSpot::Accordion => 0.8,
            GripSpot::Roof => 1.5,
            GripSpot::Wall => 2.0,
        }
    }

    fn hidden_danger(&self) -> f32 {
        match self {
            GripSpot::Accordion => 0.03,
            GripSpot::Nose => 0.08,
            GripSpot::Roof => 0.14,
            GripSpot::Wall => 0.22,
        }
    }
}

struct Train {
    kind: TrainKind,
    dir: f32,
    x: f32,
    length: f32,
    height: f32,
    stop_timer: f32,
    stopping: bool,
    emergency_stopped: bool,
    travel_progress: f32,
    in_transit: bool,
}

struct Guard {
    x: f32,
    dir: f32,
    stun_timer: f32,
}

struct Station {
    id: usize,
    name: &'static str,
    feature: &'static str,
}

const STATIONS: [Station; 5] = [
    Station { id: 0, name: "1. ЦЕНТРАЛЬНЫЙ ВОКЗАЛ", feature: "ЛАРЁК СНАРЯЖЕНИЯ" },
    Station { id: 1, name: "2. РЕЧНОЙ МОСТ", feature: "ВЕТЕР + МОНЕТЫ x1.5" },
    Station { id: 2, name: "3. ТЦ РЫНОК", feature: "МАГАЗИН (БИТА И ДЫМ)" },
    Station { id: 3, name: "4. ПРОМЗОНА / ДЕПО", feature: "ДОЛГИЕ СТОЯНКИ + ЛУТ" },
    Station { id: 4, name: "5. ЛЕСНАЯ", feature: "КУСТЫ (СБРОС РОЗЫСКА)" },
];

struct Player {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    facing: f32,
    on_ground: bool,
    gripped: Option<GripSpot>,
    grip_offset_x: f32,
    grip_offset_y: f32,
    coins: i32,
    wanted: i32,
    has_gloves: bool,
    has_sneakers: bool,
    has_bat: bool,
    smoke_count: i32,
    grabbed: bool,
    escape_progress: f32,
    grab_timer: f32,
    bush_timer: f32,
    scarf_wave: f32,
}
fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        1.0,
    )
}

fn draw_sky_and_time(time_of_day: f32, w: f32, h: f32) -> f32 {
    let (top, bot, darkness) = if time_of_day < 0.4 {
        (Color::from_rgba(65, 145, 235, 255), Color::from_rgba(175, 220, 255, 255), 0.0)
    } else if time_of_day < 0.65 {
        let t = ((time_of_day - 0.4) / 0.25).min(1.0);
        let top = lerp_color(Color::from_rgba(65, 145, 235, 255), Color::from_rgba(88, 36, 98, 255), t);
        let bot = lerp_color(Color::from_rgba(175, 220, 255, 255), Color::from_rgba(235, 128, 72, 255), t);
        (top, bot, t * 0.35)
    } else if time_of_day < 0.9 {
        let t = ((time_of_day - 0.65) / 0.15).min(1.0);
        let top = lerp_color(Color::from_rgba(88, 36, 98, 255), Color::from_rgba(16, 22, 48, 255), t);
        let bot = lerp_color(Color::from_rgba(235, 128, 72, 255), Color::from_rgba(38, 48, 86, 255), t);
        (top, bot, 0.35 + t * 0.45)
    } else {
        let t = ((time_of_day - 0.9) / 0.1).min(1.0);
        let top = lerp_color(Color::from_rgba(16, 22, 48, 255), Color::from_rgba(65, 145, 235, 255), t);
        let bot = lerp_color(Color::from_rgba(38, 48, 86, 255), Color::from_rgba(175, 220, 255, 255), t);
        (top, bot, 0.8 * (1.0 - t))
    };

    let steps = 24;
    for i in 0..steps {
        let f = i as f32 / steps as f32;
        let c = lerp_color(top, bot, f);
        draw_rectangle(0.0, h * f, w, h / steps as f32 + 2.0, c);
    }

    if darkness > 0.45 {
        for i in 0..25 {
            let sx = ((i * 197) % 1000) as f32 / 1000.0 * w;
            let sy = ((i * 89) % 450) as f32 / 1000.0 * h;
            draw_circle(sx, sy, 2.0, Color::new(1.0, 1.0, 0.9, darkness));
        }
    }

    darkness
}

fn draw_pug(x: f32, y: f32, facing: f32, speed: f32, wave: f32, grabbed: bool) {
    let f = if facing >= 0.0 { 1.0 } else { -1.0 };
    let body_col = Color::from_rgba(226, 189, 138, 255);
    let dark_col = Color::from_rgba(45, 32, 28, 255);
    let scarf_col = Color::from_rgba(218, 42, 48, 255);

    let tail_x = x - f * 22.0;
    draw_circle(tail_x, y - 18.0, 8.0, body_col);
    draw_circle(tail_x, y - 18.0, 3.5, Color::from_rgba(175, 135, 90, 255));

    draw_circle(x - f * 12.0, y + 6.0, 6.0, body_col);
    draw_circle(x + f * 14.0, y + 6.0, 6.0, body_col);

    draw_ellipse(x, y - 6.0, 22.0, 14.0, 0.0, body_col);

    let neck_x = x + f * 11.0;
    draw_circle(neck_x, y - 12.0, 9.0, scarf_col);
    let stretch = (speed / 250.0).clamp(0.4, 2.4);
    let w1 = (wave * 8.0).sin() * 6.0;
    let w2 = (wave * 8.0 + 1.5).sin() * 9.0;
    draw_line(
        neck_x,
        y - 14.0,
        neck_x - f * 26.0 * stretch,
        y - 18.0 + w1,
        6.0,
        scarf_col,
    );
    draw_line(
        neck_x - f * 26.0 * stretch,
        y - 18.0 + w1,
        neck_x - f * 48.0 * stretch,
        y - 12.0 + w2,
        5.0,
        scarf_col,
    );

    let head_x = x + f * 20.0;
    let head_y = y - 15.0;
    draw_circle(head_x, head_y, 13.0, body_col);

    draw_circle(head_x + f * 7.0, head_y + 2.0, 7.0, dark_col);
    draw_ellipse(head_x - f * 3.0, head_y - 4.0, 6.5, 4.5, -0.3 * f, dark_col);

    draw_circle(head_x + f * 4.0, head_y - 3.0, 3.2, WHITE);
    draw_circle(head_x + f * 5.0, head_y - 3.0, 1.8, BLACK);

    if !grabbed {
        draw_line(
            head_x + f * 8.0,
            head_y + 5.0,
            head_x - f * (6.0 + stretch * 5.0),
            head_y + 6.0 + w1 * 0.3,
            3.5,
            Color::from_rgba(240, 115, 155, 255),
        );
    }
}
fn draw_detailed_train(train: &Train, rail_y: f32, darkness: f32) {
    let x = train.x;
    let w = train.length;
    let h = train.height;
    let top_y = rail_y - h - 14.0;
    let lit = darkness > 0.25;

    let mut px = (x / 320.0).floor() * 320.0;
    while px < x + w + 320.0 {
        draw_rectangle(px, top_y - 95.0, 8.0, h + 110.0, Color::from_rgba(65, 58, 78, 255));
        draw_line(px - 30.0, top_y - 75.0, px + 38.0, top_y - 75.0, 4.0, Color::from_rgba(65, 58, 78, 255));
        px += 320.0;
    }

    let car_w = (w - 36.0) * 0.5;
    let cars = [x, x + car_w + 36.0];

    let acc_x = x + car_w;
    draw_rectangle(acc_x, top_y + 10.0, 36.0, h - 12.0, Color::from_rgba(52, 56, 66, 255));
    for i in 0..5 {
        let gx = acc_x + 4.0 + i as f32 * 6.5;
        draw_line(gx, top_y + 10.0, gx, top_y + h - 2.0, 2.5, Color::from_rgba(30, 32, 38, 255));
    }

    for (idx, &cx) in cars.iter().enumerate() {
        let is_left_nose = idx == 0;
        let is_right_nose = idx == 1;

        let (body_c, stripe1, stripe2) = match train.kind {
            TrainKind::Sapsan => (
                Color::from_rgba(242, 245, 250, 255),
                Color::from_rgba(25, 78, 175, 255),
                Color::from_rgba(218, 38, 44, 255),
            ),
            TrainKind::Lastochka => (
                Color::from_rgba(215, 220, 228, 255),
                Color::from_rgba(212, 32, 38, 255),
                Color::from_rgba(70, 75, 85, 255),
            ),
            TrainKind::Ivolga => (
                Color::from_rgba(245, 245, 248, 255),
                Color::from_rgba(235, 95, 35, 255),
                Color::from_rgba(55, 62, 74, 255),
            ),
            TrainKind::Ep2d => (
                Color::from_rgba(232, 236, 242, 255),
                Color::from_rgba(225, 115, 25, 255),
                Color::from_rgba(140, 148, 160, 255),
            ),
        };

        draw_rectangle(cx, top_y, car_w, h, body_c);
        draw_rectangle(cx, top_y, car_w, 12.0, stripe1);
        draw_rectangle(cx, top_y + h - 26.0, car_w, 11.0, stripe1);
        draw_rectangle(cx, top_y + h - 15.0, car_w, 15.0, stripe2);

        if is_left_nose {
            draw_triangle(vec2(cx, top_y), vec2(cx, top_y + h), vec2(cx - 46.0, top_y + h), body_c);
            draw_triangle(vec2(cx, top_y + h - 15.0), vec2(cx, top_y + h), vec2(cx - 46.0, top_y + h), stripe2);
            draw_triangle(
                vec2(cx - 4.0, top_y + 14.0),
                vec2(cx - 4.0, top_y + 46.0),
                vec2(cx - 28.0, top_y + 46.0),
                Color::from_rgba(32, 38, 48, 255),
            );
            let head_light = if train.dir < 0.0 { YELLOW } else { RED };
            draw_circle(cx - 32.0, top_y + h - 18.0, 7.0, head_light);
        }
        if is_right_nose {
            draw_triangle(vec2(cx + car_w, top_y), vec2(cx + car_w, top_y + h), vec2(cx + car_w + 46.0, top_y + h), body_c);
            draw_triangle(vec2(cx + car_w, top_y + h - 15.0), vec2(cx + car_w, top_y + h), vec2(cx + car_w + 46.0, top_y + h), stripe2);
            draw_triangle(
                vec2(cx + car_w + 4.0, top_y + 14.0),
                vec2(cx + car_w + 4.0, top_y + 46.0),
                vec2(cx + car_w + 28.0, top_y + 46.0),
                Color::from_rgba(32, 38, 48, 255),
            );
            let head_light = if train.dir > 0.0 { YELLOW } else { RED };
            draw_circle(cx + car_w + 32.0, top_y + h - 18.0, 7.0, head_light);
        }

        let win_bg = if lit {
            Color::from_rgba(255, 212, 82, 255)
        } else {
            Color::from_rgba(52, 68, 88, 255)
        };
        let win_count = 5;
        let step = (car_w - 40.0) / win_count as f32;
        for wi in 0..win_count {
            let wx = cx + 22.0 + wi as f32 * step;
            draw_rectangle(wx - 3.0, top_y + 18.0, step - 12.0, 34.0, Color::from_rgba(34, 40, 50, 255));
            draw_rectangle(wx, top_y + 21.0, step - 18.0, 28.0, win_bg);
        }

        let px_roof = cx + car_w * 0.5;
        draw_line(px_roof - 14.0, top_y, px_roof + 8.0, top_y - 16.0, 3.0, DARKGRAY);
        draw_line(px_roof + 8.0, top_y - 16.0, px_roof - 10.0, top_y - 28.0, 3.0, DARKGRAY);
        draw_line(px_roof - 22.0, top_y - 28.0, px_roof + 6.0, top_y - 28.0, 3.5, BLACK);

        for &wx in &[cx + 42.0, cx + car_w - 42.0] {
            draw_circle(wx, rail_y - 11.0, 12.0, Color::from_rgba(55, 62, 72, 255));
            draw_circle(wx, rail_y - 11.0, 6.0, LIGHTGRAY);
        }
    }
}
fn draw_station_bg(station_idx: usize, w: f32, platform_y: f32, darkness: f32) {
    match station_idx {
        0 => {
            draw_rectangle(w * 0.18, platform_y - 230.0, w * 0.64, 230.0, Color::from_rgba(218, 198, 172, 255));
            draw_circle(w * 0.5, platform_y - 230.0, 140.0, Color::from_rgba(120, 185, 225, 190));
            draw_circle(w * 0.5, platform_y - 185.0, 28.0, WHITE);
            draw_circle_lines(w * 0.5, platform_y - 185.0, 28.0, 4.0, DARKBROWN);
            draw_line(w * 0.5, platform_y - 185.0, w * 0.5, platform_y - 203.0, 3.0, BLACK);
            draw_line(w * 0.5, platform_y - 185.0, w * 0.5 + 14.0, platform_y - 185.0, 3.0, BLACK);
            draw_rectangle(w * 0.72, platform_y - 115.0, 150.0, 115.0, Color::from_rgba(45, 125, 185, 255));
            draw_rectangle(w * 0.71, platform_y - 130.0, 170.0, 20.0, Color::from_rgba(225, 65, 55, 255));
            draw_rectangle(w * 0.74, platform_y - 95.0, 110.0, 45.0, Color::from_rgba(255, 235, 140, 255));
        }
        1 => {
            draw_rectangle(0.0, platform_y + 20.0, w, 160.0, Color::from_rgba(38, 110, 175, 255));
            for i in 0..8 {
                let ax = i as f32 * (w / 7.0);
                draw_circle_lines(ax, platform_y - 20.0, 110.0, 6.0, Color::from_rgba(165, 55, 55, 255));
            }
        }
        2 => {
            draw_rectangle(w * 0.1, platform_y - 210.0, w * 0.8, 210.0, Color::from_rgba(145, 152, 165, 255));
            draw_rectangle(w * 0.68, platform_y - 125.0, 175.0, 125.0, Color::from_rgba(48, 38, 62, 255));
            draw_rectangle(w * 0.67, platform_y - 140.0, 195.0, 22.0, Color::from_rgba(235, 145, 35, 255));
        }
        3 => {
            draw_rectangle(w * 0.12, platform_y - 190.0, 260.0, 190.0, Color::from_rgba(148, 72, 58, 255));
            draw_rectangle(w * 0.55, platform_y - 240.0, 65.0, 240.0, Color::from_rgba(110, 115, 125, 255));
        }
        _ => {
            for i in 0..10 {
                let tx = 60.0 + i as f32 * (w / 9.5);
                draw_rectangle(tx - 6.0, platform_y - 110.0, 12.0, 110.0, Color::from_rgba(92, 62, 42, 255));
                draw_triangle(
                    vec2(tx, platform_y - 220.0),
                    vec2(tx - 45.0, platform_y - 90.0),
                    vec2(tx + 45.0, platform_y - 90.0),
                    Color::from_rgba(38, 115, 58, 255),
                );
            }
            draw_circle(w * 0.84, platform_y - 28.0, 42.0, Color::from_rgba(28, 138, 62, 255));
            draw_circle(w * 0.89, platform_y - 24.0, 36.0, Color::from_rgba(34, 156, 70, 255));
        }
    }

    for &lx in &[w * 0.22, w * 0.5, w * 0.78] {
        draw_rectangle(lx - 3.0, platform_y - 150.0, 6.0, 150.0, DARKGRAY);
        let lamp_c = if darkness > 0.25 { YELLOW } else { LIGHTGRAY };
        draw_circle(lx, platform_y - 154.0, 8.0, lamp_c);
        if darkness > 0.25 {
            draw_triangle(
                vec2(lx, platform_y - 150.0),
                vec2(lx - 75.0, platform_y),
                vec2(lx + 75.0, platform_y),
                Color::new(1.0, 0.95, 0.6, darkness * 0.28),
            );
        }
    }
}

fn draw_guard(g: &Guard, platform_y: f32, darkness: f32) {
    let col = if g.stun_timer > 0.0 {
        GRAY
    } else {
        Color::from_rgba(28, 46, 88, 255)
    };
    draw_rectangle(g.x - 14.0, platform_y - 68.0, 28.0, 46.0, col);
    draw_circle(g.x, platform_y - 80.0, 12.0, Color::from_rgba(235, 195, 165, 255));
    draw_rectangle(g.x - 14.0, platform_y - 94.0, 28.0, 8.0, DARKBLUE);
    if g.stun_timer <= 0.0 {
        let alpha = if darkness > 0.25 { 0.32 } else { 0.14 };
        draw_triangle(
            vec2(g.x + g.dir * 14.0, platform_y - 54.0),
            vec2(g.x + g.dir * 165.0, platform_y - 95.0),
            vec2(g.x + g.dir * 165.0, platform_y - 5.0),
            Color::new(1.0, 0.95, 0.55, alpha),
        );
    }
}

fn draw_star_icon(cx: f32, cy: f32, r: f32, filled: bool) {
    let col = if filled { GOLD } else { Color::from_rgba(90, 95, 110, 200) };
    let mut pts = Vec::with_capacity(10);
    for i in 0..10 {
        let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        let rad = if i % 2 == 0 { r } else { r * 0.45 };
        pts.push(vec2(cx + angle.cos() * rad, cy + angle.sin() * rad));
    }
    for i in 0..10 {
        let next = (i + 1) % 10;
        draw_triangle(vec2(cx, cy), pts[i], pts[next], col);
    }
}

fn button_touched(rect: Rect) -> bool {
    if is_mouse_button_pressed(MouseButton::Left) {
        let (mx, my) = mouse_position();
        if rect.contains(vec2(mx, my)) {
            return true;
        }
    }
    for t in touches() {
        if t.phase == TouchPhase::Started && rect.contains(t.position) {
            return true;
        }
    }
    false
}
#[macroquad::main("Мопс Зацепер")]
async fn main() {
    let font = load_ttf_font("assets/font.ttf").await.ok();

    let draw_txt = |text: &str, x: f32, y: f32, size: u16, color: Color| {
        draw_text_ex(
            text,
            x,
            y,
            TextParams {
                font: font.as_ref(),
                font_size: size,
                color,
                ..Default::default()
            },
        );
    };

    let mut state = GameState::Menu;
    let mut time_of_day = 0.48f32;
    let mut station_idx: usize = 0;
    let mut jail_timer = 0.0f32;
    let mut jail_max = 5.0f32;
    let mut jail_report = String::new();
    let mut status_banner = String::new();
    let mut banner_timer = 0.0f32;

    let mut player = Player {
        x: 260.0,
        y: 0.0,
        vx: 0.0,
        vy: 0.0,
        facing: 1.0,
        on_ground: true,
        gripped: None,
        grip_offset_x: 0.0,
        grip_offset_y: 0.0,
        coins: 100,
        wanted: 0,
        has_gloves: false,
        has_sneakers: false,
        has_bat: false,
        smoke_count: 0,
        grabbed: false,
        escape_progress: 0.0,
        grab_timer: 0.0,
        bush_timer: 0.0,
        scarf_wave: 0.0,
    };

    let mut train = Train {
        kind: TrainKind::Sapsan,
        dir: 1.0,
        x: -750.0,
        length: 620.0,
        height: 86.0,
        stop_timer: 0.0,
        stopping: false,
        emergency_stopped: false,
        travel_progress: 0.0,
        in_transit: false,
    };
    let mut next_train_timer = 3.0f32;

    let mut guards = vec![Guard { x: 760.0, dir: -1.0, stun_timer: 0.0 }];
    let mut depot_coin_x = 520.0f32;
    let mut depot_coin_active = true;

    loop {
        let dt = get_frame_time().min(0.05);
        let w = screen_width();
        let h = screen_height();
        let platform_y = h * 0.72;
        let rail_y = platform_y + 18.0;

        time_of_day = (time_of_day + dt * 0.012) % 1.0;
        let darkness = draw_sky_and_time(time_of_day, w, h);

        if banner_timer > 0.0 {
            banner_timer -= dt;
        }

        match state {
            GameState::Menu => {
                draw_station_bg(0, w, platform_y, darkness);
                draw_rectangle(0.0, platform_y, w, h - platform_y, Color::from_rgba(68, 72, 82, 255));
                draw_rectangle(0.0, rail_y, w, 6.0, LIGHTGRAY);

                train.x += 480.0 * dt;
                if train.x > w + 120.0 {
                    train.x = -train.length - 100.0;
                }
                draw_detailed_train(&train, rail_y, darkness);

                let menu_guard = Guard {
                    x: w * 0.68 + (get_time() as f32 * 0.8).sin() * 90.0,
                    dir: (get_time() as f32 * 0.8).cos().signum(),
                    stun_timer: 0.0,
                };
                draw_guard(&menu_guard, platform_y, darkness);

                draw_txt("МОПС ЗАЦЕПЕР", w * 0.5 - 210.0, 78.0, 52, BLACK);
                draw_txt("МОПС ЗАЦЕПЕР", w * 0.5 - 214.0, 74.0, 52, Color::from_rgba(255, 215, 65, 255));

                let play_rect = Rect::new(45.0, h * 0.36, 240.0, 74.0);
                let exit_rect = Rect::new(45.0, h * 0.36 + 96.0, 240.0, 74.0);

                draw_rectangle(play_rect.x, play_rect.y, play_rect.w, play_rect.h, Color::from_rgba(46, 178, 82, 245));
                draw_rectangle_lines(play_rect.x, play_rect.y, play_rect.w, play_rect.h, 4.0, WHITE);
                draw_txt("ИГРАТЬ", play_rect.x + 56.0, play_rect.y + 48.0, 34, WHITE);

                draw_rectangle(exit_rect.x, exit_rect.y, exit_rect.w, exit_rect.h, Color::from_rgba(185, 52, 58, 245));
                draw_rectangle_lines(exit_rect.x, exit_rect.y, exit_rect.w, exit_rect.h, 4.0, WHITE);
                draw_txt("ВЫЙТИ", exit_rect.x + 64.0, exit_rect.y + 48.0, 34, WHITE);

                if button_touched(play_rect) {
                    player.x = 240.0;
                    player.y = platform_y;
                    player.gripped = None;
                    train.x = -train.length - 150.0;
                    train.in_transit = false;
                    state = GameState::Playing;
                }
                if button_touched(exit_rect) {
                    std::process::exit(0);
                }
            }

            GameState::Playing => {
                if !train.in_transit {
                    draw_station_bg(station_idx, w, platform_y, darkness);
                    draw_rectangle(0.0, platform_y, w, h - platform_y, Color::from_rgba(72, 76, 86, 255));
                } else if station_idx == 1 {
                    draw_rectangle(0.0, platform_y + 20.0, w, h, Color::from_rgba(35, 105, 170, 255));
                } else {
                    draw_rectangle(0.0, platform_y + 18.0, w, h, Color::from_rgba(48, 88, 52, 255));
                }
                draw_rectangle(0.0, rail_y, w, 6.0, LIGHTGRAY);

                if !train.in_transit && station_idx == 3 && depot_coin_active {
                    draw_circle(depot_coin_x, platform_y - 18.0, 12.0, GOLD);
                    if (player.x - depot_coin_x).abs() < 32.0 {
                        player.coins += 20;
                        depot_coin_active = false;
                        status_banner = "+20 МОНЕТ В ДЕПО!".to_string();
                        banner_timer = 2.0;
                    }
                }

                if train.in_transit {
                    let spd = if train.emergency_stopped { 0.0 } else { train.kind.speed() };
                    train.x = w * 0.5 - train.length * 0.5 + (get_time() as f32 * 25.0).sin() * 2.0;
                    train.travel_progress += spd * dt * 0.22;
                    player.scarf_wave += dt * (spd / 120.0);

                    if player.wanted >= 4 && !train.emergency_stopped && train.travel_progress > 35.0 {
                        train.emergency_stopped = true;
                        status_banner = "4 ЗВЕЗДЫ! ЭКСТРЕННАЯ ОСТАНОВКА ПОЕЗДА!".to_string();
                        banner_timer = 3.5;
                        guards = vec![
                            Guard { x: train.x - 40.0, dir: 1.0, stun_timer: 0.0 },
                            Guard { x: train.x + train.length + 40.0, dir: -1.0, stun_timer: 0.0 },
                        ];
                    }

                    if let Some(spot) = player.gripped {
                        if !train.emergency_stopped {
                            let mut risk = spot.hidden_danger() * (spd / 320.0);
                            if station_idx == 1 {
                                risk *= 1.45;
                            }
                            if player.has_gloves {
                                risk *= 0.45;
                            }
                            if rand::gen_range(0.0, 1.0) < risk * dt {
                                player.gripped = None;
                                train.in_transit = false;
                                train.emergency_stopped = false;
                                player.x = w * 0.4;
                                player.y = platform_y;
                                status_banner = "ТЫ СОРВАЛСЯ С ПОЕЗДА!".to_string();
                                banner_timer = 2.5;
                            }
                        }
                    }

                    if train.travel_progress >= 100.0 {
                        train.in_transit = false;
                        train.travel_progress = 0.0;
                        if train.dir > 0.0 {
                            station_idx = (station_idx + 1) % 5;
                        } else {
                            station_idx = (station_idx + 4) % 5;
                        }
                        depot_coin_active = true;
                        let guard_count = if station_idx == 2 { 3 } else if station_idx == 4 { 0 } else { 1 + (player.wanted / 2) as usize };
                        guards = (0..guard_count)
                            .map(|i| Guard {
                                x: 420.0 + i as f32 * 180.0,
                                dir: if i % 2 == 0 { -1.0 } else { 1.0 },
                                stun_timer: 0.0,
                            })
                            .collect();

                        if let Some(spot) = player.gripped {
                            let bridge_mult = if station_idx == 2 { 1.5 } else { 1.0 };
                            let earned = ((train.kind.base_reward() as f32) * spot.reward_mult() * bridge_mult) as i32;
                            player.coins += earned;
                            status_banner = format!("ПРИБЫЛИ! +{} МОНЕТ ЗА ЗАЦЕП", earned);
                            banner_timer = 2.5;
                        }
                        train.x = w * 0.5 - train.length * 0.5;
                        train.stopping = true;
                        train.stop_timer = if station_idx == 3 { 8.5 } else { 5.0 };
                    }
                } else if train.stopping {
                    train.stop_timer -= dt;
                    if train.stop_timer <= 0.0 {
                        train.stopping = false;
                    }
                } else {
                    let spd = train.kind.speed() * 0.65;
                    train.x += train.dir * spd * dt;
                    let center_x = w * 0.5 - train.length * 0.5;
                    if (train.x - center_x).abs() < 12.0 && next_train_timer <= 0.0 {
                        train.x = center_x;
                        train.stopping = true;
                        train.stop_timer = if station_idx == 3 { 8.5 } else { 4.5 };
                        next_train_timer = 8.0;
                    }
                    if (train.dir > 0.0 && train.x > w + 150.0) || (train.dir < 0.0 && train.x < -train.length - 150.0) {
                        if player.gripped.is_some() {
train.in_transit = true;
train.travel_progress = 0.0;
} else {
next_train_timer -= dt;
if next_train_timer <= 0.0 {
train.kind = match rand::gen_range(0, 4) {
0 => TrainKind::Ep2d,
1 => TrainKind::Ivolga,
2 => TrainKind::Lastochka,
_ => TrainKind::Sapsan,
};
train.dir = if rand::gen_range(0, 2) == 0 { 1.0 } else { -1.0 };
train.x = if train.dir > 0.0 { -train.length - 80.0 } else { w + 80.0 };
}
}
}
}
draw_detailed_train(&train, rail_y, darkness);
                              let joy_center = vec2(115.0, h - 105.0);
                let joy_r = 58.0;
                draw_circle(joy_center.x, joy_center.y, joy_r, Color::new(1.0, 1.0, 1.0, 0.18));
                draw_circle_lines(joy_center.x, joy_center.y, joy_r, 3.0, Color::new(1.0, 1.0, 1.0, 0.45));

                let mut move_x = 0.0f32;
                let mut stick_pos = joy_center;

                if is_mouse_button_down(MouseButton::Left) {
                    let m = vec2(mouse_position().0, mouse_position().1);
                    if m.distance(joy_center) < joy_r * 1.8 {
                        let diff = m - joy_center;
                        let clamped = diff.clamp_length_max(joy_r * 0.75);
                        stick_pos = joy_center + clamped;
                        move_x = clamped.x / (joy_r * 0.75);
                    }
                }
                for t in touches() {
                    if t.position.distance(joy_center) < joy_r * 1.8 {
                        let diff = t.position - joy_center;
                        let clamped = diff.clamp_length_max(joy_r * 0.75);
                        stick_pos = joy_center + clamped;
                        move_x = clamped.x / (joy_r * 0.75);
                    }
                }
                draw_circle(stick_pos.x, stick_pos.y, 24.0, Color::new(1.0, 1.0, 1.0, 0.55));

                let jump_rect = Rect::new(w - 115.0, h - 135.0, 86.0, 86.0);
                let grip_rect = Rect::new(w - 220.0, h - 125.0, 86.0, 76.0);
                let bat_rect = Rect::new(w - 320.0, h - 125.0, 82.0, 76.0);

                draw_circle(jump_rect.x + 43.0, jump_rect.y + 43.0, 42.0, Color::from_rgba(65, 165, 235, 210));
                draw_triangle(
                    vec2(jump_rect.x + 43.0, jump_rect.y + 22.0),
                    vec2(jump_rect.x + 25.0, jump_rect.y + 54.0),
                    vec2(jump_rect.x + 61.0, jump_rect.y + 54.0),
                    WHITE,
                );

                let near_shop = !train.in_transit && ((station_idx == 0 && player.x > w * 0.68) || (station_idx == 2 && player.x > w * 0.65));
                let grip_label = if near_shop {
                    "ЛАРЁК"
                } else if player.gripped.is_some() {
                    "СЛЕЗТЬ"
                } else {
                    "ЗАЦЕП"
                };
                draw_rectangle(grip_rect.x, grip_rect.y, grip_rect.w, grip_rect.h, Color::from_rgba(235, 155, 42, 225));
                draw_rectangle_lines(grip_rect.x, grip_rect.y, grip_rect.w, grip_rect.h, 3.0, WHITE);
                draw_txt(grip_label, grip_rect.x + 12.0, grip_rect.y + 44.0, 20, WHITE);

                if player.has_bat {
                    draw_rectangle(bat_rect.x, bat_rect.y, bat_rect.w, bat_rect.h, Color::from_rgba(195, 58, 58, 225));
                    draw_rectangle_lines(bat_rect.x, bat_rect.y, bat_rect.w, bat_rect.h, 3.0, WHITE);
                    draw_txt("БИТА", bat_rect.x + 16.0, bat_rect.y + 44.0, 20, WHITE);
                }
                if !player.grabbed {
                    let run_spd = if player.has_sneakers { 290.0 } else { 220.0 };
                    if let Some(spot) = player.gripped {
                        player.x = train.x + player.grip_offset_x;
                        player.y = rail_y + player.grip_offset_y;
                        player.facing = train.dir;
                        if button_touched(grip_rect) || button_touched(jump_rect) {
                            player.gripped = None;
                            player.vy = -340.0;
                            if train.in_transit {
                                train.in_transit = false;
                                train.emergency_stopped = false;
                                player.y = platform_y;
                            }
                        }
                        let _ = spot;
                    } else {
                        player.vx = move_x * run_spd;
                        if move_x.abs() > 0.1 {
                            player.facing = move_x.signum();
                            player.scarf_wave += dt * 1.4;
                        }
                        if button_touched(jump_rect) && player.on_ground {
                            player.vy = -440.0;
                            player.on_ground = false;
                        }
                        player.vy += 980.0 * dt;
                        player.x = (player.x + player.vx * dt).clamp(30.0, w - 30.0);
                        player.y += player.vy * dt;
                        if player.y >= platform_y {
                            player.y = platform_y;
                            player.vy = 0.0;
                            player.on_ground = true;
                        }

                        if !train.in_transit && station_idx == 4 && player.x > w * 0.80 && player.wanted > 0 {
                            player.bush_timer += dt;
                            if player.bush_timer >= 3.5 {
                                player.wanted -= 1;
                                player.bush_timer = 0.0;
                                status_banner = "РОЗЫСК СНИЖЕН В КУСТАХ!".to_string();
                                banner_timer = 2.0;
                            }
                        } else {
                            player.bush_timer = 0.0;
                        }

                        if button_touched(grip_rect) {
                            if near_shop {
                                state = GameState::Shop;
                            } else if player.x >= train.x - 50.0 && player.x <= train.x + train.length + 50.0 {
                                let rel_x = player.x - train.x;
                                let mid = train.length * 0.5;
                                let spot = if player.y < platform_y - 45.0 {
                                    GripSpot::Roof
                                } else if (rel_x - mid).abs() < 45.0 {
                                    GripSpot::Accordion
                                } else if rel_x < 45.0 || rel_x > train.length - 45.0 {
                                    GripSpot::Nose
                                } else {
                                    GripSpot::Wall
                                };
                                player.gripped = Some(spot);
                                player.grip_offset_x = rel_x.clamp(-32.0, train.length + 32.0);
                                player.grip_offset_y = match spot {
                                    GripSpot::Roof => -train.height - 16.0,
                                    GripSpot::Wall => -46.0,
                                    _ => -28.0,
                                };
                                status_banner = format!("ЗАЦЕП: {}", spot.label());
                                banner_timer = 1.8;
                            }
                        }
                    }
                }
                if player.has_bat && button_touched(bat_rect) {
                    for g in &mut guards {
                        if (g.x - player.x).abs() < 85.0 && g.stun_timer <= 0.0 {
                            g.stun_timer = 5.0;
                            player.wanted = (player.wanted + 2).min(4);
                            player.grabbed = false;
                            status_banner = "УДАР БИТОЙ! +2 ЗВЕЗДЫ РОЗЫСКА!".to_string();
                            banner_timer = 2.5;
                        }
                    }
                }

                for g in &mut guards {
                    if !train.in_transit || train.emergency_stopped {
                        draw_guard(g, platform_y, darkness);
                        if g.stun_timer > 0.0 {
                            g.stun_timer -= dt;
                            continue;
                        }
                        let sees_player = (g.x - player.x).abs() < 165.0
                            && (player.gripped.is_some() || player.wanted > 0);
                        if sees_player {
                            g.dir = (player.x - g.x).signum();
                            g.x += g.dir * 145.0 * dt;
                            if player.gripped.is_some() && player.wanted == 0 {
                                player.wanted = 1;
                            }
                        } else {
                            g.x += g.dir * 65.0 * dt;
                            if g.x < 120.0 || g.x > w - 120.0 {
                                g.dir *= -1.0;
                            }
                        }

                        if (g.x - player.x).abs() < 34.0 && !player.grabbed {
                            player.grabbed = true;
                            player.gripped = None;
                            player.escape_progress = 0.25;
                            player.grab_timer = 3.2;
                        }
                    }
                }
                if player.grabbed {
                    player.grab_timer -= dt;
                    let esc_rect = Rect::new(w * 0.5 - 140.0, h * 0.42, 280.0, 84.0);
                    draw_rectangle(esc_rect.x, esc_rect.y, esc_rect.w, esc_rect.h, Color::from_rgba(220, 38, 46, 245));
                    draw_rectangle_lines(esc_rect.x, esc_rect.y, esc_rect.w, esc_rect.h, 4.0, YELLOW);
                    draw_txt("ВЫРВАТЬСЯ!", esc_rect.x + 56.0, esc_rect.y + 44.0, 30, WHITE);
                    draw_rectangle(esc_rect.x + 20.0, esc_rect.y + 58.0, 240.0 * player.escape_progress, 12.0, GOLD);

                    if button_touched(esc_rect) {
                        player.escape_progress += 0.22;
                    }
                    if player.escape_progress >= 1.0 {
                        player.grabbed = false;
                        player.wanted = (player.wanted + 1).min(4);
                        player.x = (player.x - player.facing * 95.0).clamp(40.0, w - 40.0);
                        status_banner = "ВЫРВАЛСЯ! +1 ЗВЕЗДА РОЗЫСКА!".to_string();
                        banner_timer = 2.0;
                    } else if player.grab_timer <= 0.0 {
                        player.grabbed = false;
                        let stars = player.wanted.max(1);
                        jail_max = (stars as f32 * 5.0).min(20.0);
                        jail_timer = jail_max;
                        if stars >= 4 {
                            let lost = player.coins / 2;
                            player.coins -= lost;
                            player.has_bat = false;
                            jail_report = format!("4 ЗВЕЗДЫ (ХАОС): ИЗЪЯТО 50% МОНЕТ (-{}) И БИТА!", lost);
                        } else {
                            let fine = (stars * 25).min(player.coins);
                            player.coins -= fine;
                            jail_report = format!("РОЗЫСК {} ЗВ.: ШТРАФ -{} МОНЕТ.", stars, fine);
                        }
                        player.wanted = 0;
                        station_idx = 0;
                        train.in_transit = false;
                        train.emergency_stopped = false;
                        state = GameState::Jail;
                    }
                }

                draw_pug(
                    player.x,
                    player.y - 12.0,
                    player.facing,
                    if player.gripped.is_some() { train.kind.speed() } else { player.vx.abs() },
                    player.scarf_wave,
                    player.grabbed,
                );

                draw_rectangle(14.0, 12.0, w - 28.0, 44.0, Color::from_rgba(18, 22, 32, 200));
                draw_txt(&format!("МОНЕТЫ: {}", player.coins), 26.0, 40.0, 22, GOLD);

                for s in 0..4 {
                    draw_star_icon(210.0 + s as f32 * 28.0, 33.0, 11.0, s < player.wanted);
                }

                let arrow = if train.dir > 0.0 { "->" } else { "<-" };
                let board = format!(
                    "{} | ПОЕЗД: {} {}",
                    STATIONS[station_idx].name,
                    train.kind.name(),
                    arrow
                );
                draw_txt(&board, 345.0, 40.0, 20, Color::from_rgba(125, 235, 155, 255));

                if banner_timer > 0.0 {
                    draw_txt(&status_banner, w * 0.5 - 190.0, 92.0, 24, YELLOW);
                }
            }
            GameState::Shop => {
                draw_rectangle(0.0, 0.0, w, h, Color::from_rgba(14, 18, 28, 235));
                let title = if station_idx == 2 {
                    "ПОДПОЛЬНЫЙ МАГАЗИН (СТАНЦИЯ 3)"
                } else {
                    "ВОКЗАЛЬНЫЙ ЛАРЁК (СТАНЦИЯ 1)"
                };
                draw_txt(title, 40.0, 56.0, 30, GOLD);
                draw_txt(&format!("МОНЕТЫ: {}", player.coins), w - 230.0, 56.0, 28, WHITE);

                let card_w = (w - 140.0) / 3.0;
                let items: Vec<(&str, &str, i32, bool)> = if station_idx == 2 {
                    vec![
                        ("БИТА", "Оглушает ТБ (+2 зв.)", 150, player.has_bat),
                        ("ДЫМ. ШАШКА", "Сброс 1 звезды", 80, false),
                        ("ПЕРЧАТКИ", "Меньше шанс срыва", 120, player.has_gloves),
                    ]
                } else {
                    vec![
                        ("ПЕРЧАТКИ", "Крепче хват на Сапсане", 120, player.has_gloves),
                        ("КРОССОВКИ", "Быстрее бег от ТБ", 100, player.has_sneakers),
                        ("ОТКУП ТБ", "Снять 1 звезду", 60, player.wanted == 0),
                    ]
                };

                for (i, (name, desc, price, owned)) in items.iter().enumerate() {
                    let cx = 40.0 + i as f32 * (card_w + 30.0);
                    let cy = 95.0;
                    draw_rectangle(cx, cy, card_w, h - 205.0, Color::from_rgba(32, 38, 54, 255));
                    draw_rectangle_lines(cx, cy, card_w, h - 205.0, 3.0, SKYBLUE);
                    draw_txt(name, cx + 18.0, cy + 44.0, 26, WHITE);
                    draw_txt(desc, cx + 18.0, cy + 84.0, 18, LIGHTGRAY);

                    let buy_rect = Rect::new(cx + 18.0, cy + h - 280.0, card_w - 36.0, 54.0);
                    let btn_col = if *owned {
                        DARKGRAY
                    } else if player.coins >= *price {
                        Color::from_rgba(45, 168, 82, 255)
                    } else {
                        Color::from_rgba(120, 52, 52, 255)
                    };
                    draw_rectangle(buy_rect.x, buy_rect.y, buy_rect.w, buy_rect.h, btn_col);
                    let btn_txt = if *owned {
                        "КУПЛЕНО".to_string()
                    } else {
                        format!("КУПИТЬ: {}", price)
                    };
                    draw_txt(&btn_txt, buy_rect.x + 24.0, buy_rect.y + 36.0, 22, WHITE);

                    if !owned && player.coins >= *price && button_touched(buy_rect) {
                        player.coins -= *price;
                        if station_idx == 2 {
                            match i {
                                0 => player.has_bat = true,
                                1 => {
                                    player.smoke_count += 1;
                                    player.wanted = (player.wanted - 1).max(0);
                                }
                                _ => player.has_gloves = true,
                            }
                        } else {
                            match i {
                                0 => player.has_gloves = true,
                                1 => player.has_sneakers = true,
                                _ => player.wanted = (player.wanted - 1).max(0),
                            }
                        }
                    }
                }

                let close_rect = Rect::new(w - 230.0, h - 82.0, 190.0, 56.0);
                draw_rectangle(close_rect.x, close_rect.y, close_rect.w, close_rect.h, RED);
                draw_txt("ЗАКРЫТЬ", close_rect.x + 36.0, close_rect.y + 38.0, 24, WHITE);
                if button_touched(close_rect) {
                    state = GameState::Playing;
                }
            }
            GameState::Jail => {
                jail_timer = (jail_timer - dt).max(0.0);
                draw_rectangle(0.0, 0.0, w, h, Color::from_rgba(24, 26, 34, 255));

                for i in 0..8 {
                    let bx = w * 0.25 + i as f32 * 55.0;
                    draw_rectangle(bx, 110.0, 10.0, 210.0, GRAY);
                }
                draw_rectangle_lines(w * 0.25 - 10.0, 110.0, 405.0, 210.0, 6.0, LIGHTGRAY);

                draw_txt("ОТДЕЛЕНИЕ ТРАНСПОРТНОЙ БЕЗОПАСНОСТИ", w * 0.5 - 290.0, 72.0, 28, RED);
                draw_txt(&jail_report, w * 0.5 - 290.0, 365.0, 22, GOLD);

                let bar_w = 420.0;
                let progress = 1.0 - (jail_timer / jail_max);
                draw_rectangle(w * 0.5 - bar_w * 0.5, 395.0, bar_w, 24.0, DARKGRAY);
                draw_rectangle(w * 0.5 - bar_w * 0.5, 395.0, bar_w * progress, 24.0, SKYBLUE);

                let out_rect = Rect::new(w * 0.5 - 160.0, h - 92.0, 320.0, 64.0);
                if jail_timer > 0.0 {
                    draw_rectangle(out_rect.x, out_rect.y, out_rect.w, out_rect.h, DARKGRAY);
                    draw_txt(
                        &format!("ОСТАЛОСЬ: {:.1} СЕК", jail_timer),
                        out_rect.x + 48.0,
                        out_rect.y + 42.0,
                        24,
                        LIGHTGRAY,
                    );
                } else {
                    draw_rectangle(out_rect.x, out_rect.y, out_rect.w, out_rect.h, GREEN);
                    draw_txt("ВЫЙТИ НА ВОКЗАЛ", out_rect.x + 42.0, out_rect.y + 42.0, 24, WHITE);
                    if button_touched(out_rect) {
                        player.x = 240.0;
                        player.y = platform_y;
                        guards = vec![Guard { x: 760.0, dir: -1.0, stun_timer: 0.0 }];
                        state = GameState::Playing;
                    }
                }
            }
        }

        next_frame().await;
    }
}
