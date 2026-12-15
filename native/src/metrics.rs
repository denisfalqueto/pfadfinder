//! Opt-in release measurements. Only active under benchmarks/desktop.py.
use crate::browser::Browser;
use gpui::{App, Context, Keystroke, Window};
use std::{
    cell::RefCell,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[derive(Default)]
struct State {
    populated: bool,
    started: bool,
    key: Option<Instant>,
    completed: usize,
}
thread_local! {static STATE: RefCell<State> = RefCell::default();}
fn stamp(label: &str, count: usize) {
    println!(
        "{label},{},{count}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
}
fn dispatch(window: &mut Window, cx: &mut App, key: &'static str) {
    assert!(
        window.dispatch_keystroke(Keystroke::parse(key).unwrap(), cx),
        "Unhandled {key}"
    );
}

pub fn observe(b: &Browser, window: &mut Window, cx: &mut Context<Browser>) {
    if std::env::var_os("PFADFINDER_BENCH_DB").is_none() {
        return;
    }
    STATE.with_borrow_mut(|s| {
        if !s.populated && !b.projects.is_empty() {
            s.populated = true;
            let count = b.projects.len();
            window.on_next_frame(move |_, _| stamp("populated", count));
        }
        if b.ready && !s.started {
            s.started = true;
            let count = b.projects.len();
            window.on_next_frame(move |_, _| stamp("ready", count));
            cx.spawn_in(window, async move |_, cx| {
                let pause = Duration::from_millis(130);
                cx.background_executor().timer(Duration::from_secs(1)).await;
                cx.update(|w, cx| dispatch(w, cx, "cmd-k")).unwrap();
                for key in ["l", "r", "v", "l", "t", "p"] {
                    cx.background_executor().timer(pause).await;
                    cx.update(|w, cx| dispatch(w, cx, key)).unwrap();
                }
                for i in 0..3 {
                    cx.background_executor().timer(pause).await;
                    cx.update(|w, cx| {
                        STATE.with_borrow_mut(|s| {
                            assert_eq!(s.completed, i);
                            s.key = Some(Instant::now());
                        });
                        dispatch(w, cx, "c")
                    })
                    .unwrap();
                    cx.background_executor()
                        .timer(Duration::from_millis(350))
                        .await;
                    cx.update(|w, cx| {
                        STATE.with_borrow(|s| assert_eq!(s.completed, i + 1));
                        if i < 2 {
                            dispatch(w, cx, "backspace")
                        } else {
                            cx.quit()
                        }
                    })
                    .unwrap();
                }
            })
            .detach();
        }
        if b.commands
            && b.palette.query == "lrvltpc"
            && !b.palette.hits.is_empty()
            && let Some(start) = s.key.take()
        {
            let n = b.palette.hits.len();
            window.on_next_frame(move |_, _| {
                println!("result,{},{}", start.elapsed().as_nanos(), n);
                STATE.with_borrow_mut(|s| s.completed += 1);
            });
        }
    });
}
