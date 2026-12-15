//! Scripted demo takes for videos. Only active with the desktop-takes feature and
//! PFADFINDER_TAKE set. Renders the window with GPUI's own renderer at 30 fps and
//! pipes the frames into ffmpeg, so the window may be hidden or covered.
use crate::browser::Browser;
use gpui::*;
use std::{
    cell::Cell,
    io::Write,
    process::{Command, Stdio},
    rc::Rc,
    sync::mpsc,
    time::Duration,
};

#[derive(Clone, Copy)]
enum Step {
    Wait(u64),
    Key(&'static str),
    Type(&'static str),
    Move(f32, f32),
    Click(f32, f32),
    RightClick(f32, f32),
}
use Step::*;

fn script(name: &str) -> Vec<Step> {
    match name {
        "palette" => vec![
            Move(700., 420.),
            Wait(900),
            Key("cmd-k"),
            Wait(5000),
            Type("lrvltpc"),
            Wait(1400),
            Key("down"),
            Wait(350),
            Key("up"),
            Wait(500),
            Key("enter"),
            Wait(1800),
        ],
        "search" => vec![
            Key("cmd-k"),
            Wait(300),
            Type("laravel-topcoat"),
            Wait(500),
            Key("enter"),
            Wait(1200),
            Key("cmd-f"),
            Wait(400),
            Type("ext:rs in:src"),
            Wait(1500),
            Key("down"),
            Wait(250),
            Key("down"),
            Wait(250),
            Key("down"),
            Wait(1500),
        ],
        "rightclick" => vec![
            Key("cmd-k"),
            Wait(300),
            Type("pfadfinder"),
            Wait(500),
            Key("enter"),
            Wait(1200),
            Move(640., 300.),
            Wait(500),
            Move(600., 262.),
            Wait(500),
            RightClick(600., 262.),
            Wait(900),
            Type("term"),
            Wait(1000),
            Key("escape"),
            Wait(500),
            Key("cmd-k"),
            Wait(300),
            Type("editor"),
            Wait(1200),
            Key("escape"),
            Wait(500),
            Key("cmd-,"),
            Wait(2200),
            Key("escape"),
            Wait(600),
        ],
        "storage" => vec![
            Move(500., 500.),
            Wait(600),
            Move(110., 190.),
            Wait(400),
            Click(110., 190.),
            Wait(5000),
        ],
        "trash" => vec![
            Key("cmd-k"),
            Wait(300),
            Type("openastro"),
            Wait(500),
            Key("enter"),
            Wait(1200),
            Key("cmd-["),
            Wait(900),
            Key("cmd-k"),
            Wait(300),
            Type("trash"),
            Wait(900),
            Key("enter"),
            Wait(2600),
            Key("escape"),
            Wait(800),
        ],
        other => panic!("Unknown take {other}"),
    }
}

thread_local! {static STARTED: Cell<bool> = const { Cell::new(false) };}

fn log(event: &str) {
    println!("{event}");
}

pub fn observe(b: &Browser, window: &mut Window, cx: &mut Context<Browser>) {
    let Some(name) = std::env::var_os("PFADFINDER_TAKE") else {
        return;
    };
    if !b.ready || STARTED.get() {
        return;
    }
    STARTED.set(true);
    let name = name.to_string_lossy().into_owned();
    let out = std::env::var("PFADFINDER_TAKE_OUT").unwrap_or_else(|_| format!("{name}.mov"));
    let (frames, rx) = mpsc::sync_channel::<(u32, u32, Vec<u8>)>(240);
    let writer = std::thread::spawn(move || {
        let mut ffmpeg: Option<std::process::Child> = None;
        for (width, height, raw) in rx {
            let child = ffmpeg.get_or_insert_with(|| {
                Command::new("ffmpeg")
                    .args([
                        "-loglevel",
                        "error",
                        "-y",
                        "-f",
                        "rawvideo",
                        "-pix_fmt",
                        "rgba",
                        "-s",
                    ])
                    .arg(format!("{width}x{height}"))
                    .args([
                        "-r",
                        "30",
                        "-i",
                        "-",
                        "-c:v",
                        "prores_ks",
                        "-profile:v",
                        "3",
                        "-pix_fmt",
                        "yuv422p10le",
                    ])
                    .arg(&out)
                    .stdin(Stdio::piped())
                    .spawn()
                    .expect("ffmpeg")
            });
            child.stdin.as_mut().unwrap().write_all(&raw).unwrap();
        }
        if let Some(mut c) = ffmpeg {
            drop(c.stdin.take());
            c.wait().unwrap();
        }
    });
    // Capture loop: one frame every 1/30 s of wall time.
    let done = Rc::new(Cell::new(false));
    let finished = done.clone();
    cx.spawn_in(window, async move |_, cx| {
        let mut n = 0u64;
        let start = std::time::Instant::now();
        loop {
            let ok = cx
                .update(|w, _| {
                    w.refresh();
                    w.render_to_image().ok()
                })
                .ok()
                .flatten();
            let Some(img) = ok else { break };
            frames
                .send((img.width(), img.height(), img.into_raw()))
                .unwrap();
            if finished.get() {
                break;
            }
            n += 1;
            let next = start + Duration::from_micros(n * 33_333);
            let now = std::time::Instant::now();
            if next > now {
                cx.background_executor().timer(next - now).await;
            }
        }
        drop(frames);
        writer.join().unwrap();
        log(&format!("frames,{n}"));
        std::process::exit(0);
    })
    .detach();
    let steps = script(&name);
    cx.spawn_in(window, async move |_, cx| {
        let t0 = std::time::Instant::now();
        let ms = || t0.elapsed().as_millis();
        let executor = cx.background_executor().clone();
        let wait = |d: u64| executor.timer(Duration::from_millis(d));
        wait(800).await;
        let mut pointer = point(px(0.), px(0.));
        for step in steps {
            match step {
                Wait(d) => wait(d).await,
                Key(k) => {
                    log(&format!("{},key,{k}", ms()));
                    cx.update(|w, cx| w.dispatch_keystroke(Keystroke::parse(k).unwrap(), cx))
                        .ok();
                }
                Type(text) => {
                    for ch in text.chars() {
                        let k: &'static str = Box::leak(
                            if ch == ' ' {
                                "space".to_string()
                            } else {
                                ch.to_string()
                            }
                            .into_boxed_str(),
                        );
                        log(&format!("{},type,{k}", ms()));
                        cx.update(|w, cx| w.dispatch_keystroke(Keystroke::parse(k).unwrap(), cx))
                            .ok();
                        wait(95 + (ch as u64 * 37) % 60).await;
                    }
                }
                Move(x, y) => {
                    let to = point(px(x), px(y));
                    for i in 1..=12 {
                        let t = i as f32 / 12.;
                        let e = t * t * (3. - 2. * t);
                        let p = pointer + (to - pointer) * e;
                        log(&format!(
                            "{},move,{:.0},{:.0}",
                            ms(),
                            f32::from(p.x),
                            f32::from(p.y)
                        ));
                        cx.update(|w, cx| {
                            w.dispatch_event(
                                PlatformInput::MouseMove(MouseMoveEvent {
                                    position: p,
                                    pressed_button: None,
                                    modifiers: Modifiers::default(),
                                }),
                                cx,
                            )
                        })
                        .ok();
                        wait(16).await;
                    }
                    pointer = to;
                }
                Click(x, y) | RightClick(x, y) => {
                    let button = if matches!(step, Click(..)) {
                        MouseButton::Left
                    } else {
                        MouseButton::Right
                    };
                    let position = point(px(x), px(y));
                    log(&format!("{},click,{x:.0},{y:.0},{button:?}", ms()));
                    cx.update(|w, cx| {
                        w.dispatch_event(
                            PlatformInput::MouseDown(MouseDownEvent {
                                button,
                                position,
                                modifiers: Modifiers::default(),
                                click_count: 1,
                                first_mouse: false,
                            }),
                            cx,
                        );
                    })
                    .ok();
                    wait(70).await;
                    cx.update(|w, cx| {
                        w.dispatch_event(
                            PlatformInput::MouseUp(MouseUpEvent {
                                button,
                                position,
                                modifiers: Modifiers::default(),
                                click_count: 1,
                            }),
                            cx,
                        );
                    })
                    .ok();
                }
            }
        }
        wait(300).await;
        done.set(true);
    })
    .detach();
}
