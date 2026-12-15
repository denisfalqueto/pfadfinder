use crate::{browser::Browser, view::*, worker::Request};
use gpui::{prelude::*, *};
use gpui_kit_assets::IconName as I;
use std::{
    path::{Path, PathBuf},
    process::Command,
};

const TERMINALS: &[&str] = &[
    "Terminal",
    "Ghostty",
    "iTerm",
    "Alacritty",
    "kitty",
    "Warp",
    "WezTerm",
];
const EDITORS: &[&str] = &[
    "VS Code",
    "Zed",
    "Cursor",
    "Sublime Text",
    "Windsurf",
    "Xcode",
    "Nova",
    "PhpStorm",
    "RustRover",
    "WebStorm",
    "BBEdit",
    "TextEdit",
];

fn app(name: &str, home: &Path) -> Option<PathBuf> {
    let bundle = format!(
        "{}.app",
        match name {
            "VS Code" => "Visual Studio Code",
            other => other,
        }
    );
    [
        PathBuf::from("/Applications"),
        home.join("Applications"),
        "/System/Applications/Utilities".into(),
        "/System/Applications".into(),
    ]
    .into_iter()
    .map(|dir| dir.join(&bundle))
    .find(|p| p.join("Contents/Info.plist").is_file())
}
pub struct Settings {
    pub visible: bool,
    pub focus: FocusHandle,
    pub terminal: &'static str,
    pub editor: &'static str,
    terminals: Vec<&'static str>,
    editors: Vec<&'static str>,
}
impl Settings {
    pub fn new(home: &Path, cx: &mut App) -> Self {
        let installed = |names: &[&'static str]| {
            names
                .iter()
                .copied()
                .filter(|name| app(name, home).is_some())
                .collect::<Vec<_>>()
        };
        let terminals = installed(TERMINALS);
        let editors = installed(EDITORS);
        Self {
            focus: cx.focus_handle(),
            visible: false,
            terminal: terminals.first().copied().unwrap_or("Terminal"),
            editor: editors.first().copied().unwrap_or("VS Code"),
            terminals,
            editors,
        }
    }
    pub fn restore(&mut self, terminal: &str, editor: &str) {
        if let Some(t) = self.terminals.iter().find(|t| **t == terminal) {
            self.terminal = t
        }
        if let Some(e) = self.editors.iter().find(|e| **e == editor) {
            self.editor = e
        }
    }
}

fn launch_command(name: &str, bundle: &Path, target: &Path, folder: bool) -> Command {
    let mut cmd = Command::new("/usr/bin/open");
    let dir = if folder {
        target
    } else {
        target.parent().unwrap_or(target)
    };
    match name {
        "Alacritty" | "kitty" | "WezTerm" => {
            cmd.arg("-na").arg(bundle).arg("--args");
            if name == "WezTerm" {
                cmd.args(["start", "--cwd"]);
            } else {
                cmd.arg(if name == "kitty" {
                    "--directory"
                } else {
                    "--working-directory"
                });
            }
            cmd.arg(dir);
        }
        _ => {
            cmd.arg("-a").arg(bundle).arg(if TERMINALS.contains(&name) {
                dir
            } else {
                target
            });
        }
    }
    cmd
}
pub fn launch(name: &str, home: &Path, path: &Path, folder: bool) -> Result<(), String> {
    let bundle = app(name, home)
        .ok_or_else(|| format!("{name} unavailable. Choose another app in Settings."))?;
    let result = launch_command(name, &bundle, path, folder)
        .output()
        .map_err(|e| e.to_string())?;
    if result.status.success() {
        Ok(())
    } else {
        Err(format!(
            "Could not open {name}. {}",
            String::from_utf8_lossy(&result.stderr).trim()
        ))
    }
}
impl Browser {
    pub fn toggle_settings(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.commands {
            self.toggle_palette(w, cx)
        }
        self.settings.visible = !self.settings.visible;
        if self.settings.visible {
            w.focus(&self.settings.focus, cx)
        } else {
            self.input.update(cx, |s, cx| s.focus(w, cx))
        }
        cx.notify()
    }
    pub fn settings_view(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut panel = v()
            .w(px(490.))
            .p_5()
            .gap_3()
            .rounded(px(14.))
            .bg(rgb(SIDE))
            .border_1()
            .border_color(rgb(0x42474d))
            .shadow_2xl()
            .child(
                h().gap_2()
                    .child(icon(I::Settings, MINT, 18.))
                    .child(
                        div()
                            .text_size(px(17.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Preferred apps"),
                    )
                    .child(div().flex_1())
                    .child(
                        h().id("done")
                            .cursor_pointer()
                            .rounded_md()
                            .px_3()
                            .py_1()
                            .bg(rgb(0x254039))
                            .text_color(rgb(MINT))
                            .child("Done")
                            .on_click(cx.listener(|b, _, w, cx| b.toggle_settings(w, cx))),
                    ),
            );
        for (label, glyph, apps, selected) in [
            (
                "Terminal",
                I::SquareTerminal,
                &self.settings.terminals,
                self.settings.terminal,
            ),
            (
                "Code editor",
                I::CodeXml,
                &self.settings.editors,
                self.settings.editor,
            ),
        ] {
            let mut choices = h().flex_wrap().gap_2();
            for &name in apps {
                let active = name == selected;
                choices = choices.child(
                    h().id(name)
                        .gap_1()
                        .h(px(32.))
                        .px_3()
                        .rounded_md()
                        .cursor_pointer()
                        .bg(rgb(if active { 0x254039 } else { LINE }))
                        .text_color(rgb(if active { MINT } else { TEXT }))
                        .hover(|d| d.bg(rgb(0x374443)))
                        .when(active, |d| d.child(icon(I::Check, MINT, 14.)))
                        .child(name)
                        .on_click(cx.listener(move |b, _, _, cx| {
                            if label == "Terminal" {
                                b.settings.terminal = name
                            } else {
                                b.settings.editor = name
                            }
                            if b.jobs
                                .send(Request::SaveApps(b.settings.terminal, b.settings.editor))
                                .is_err()
                            {
                                b.notice = "Could not save preferences".into()
                            }
                            cx.notify()
                        })),
                );
            }
            panel = panel
                .child(h().mt_2().gap_2().child(icon(glyph, DIM, 16.)).child(label))
                .child(choices);
        }
        panel =
            panel.child(
                div().mt_2().text_color(rgb(DIM)).text_size(px(12.)).child(
                    "Applies to the inspector and quick actions. Changes save automatically.",
                ),
            );
        div()
            .track_focus(&self.settings.focus)
            .absolute()
            .inset_0()
            .flex()
            .justify_center()
            .items_center()
            .bg(rgba(0x00000077))
            .occlude()
            .child(panel.on_mouse_down_out(cx.listener(|b, _, w, cx| b.toggle_settings(w, cx))))
    }
}

#[cfg(test)]
mod tests {
    use super::{EDITORS, Path, TERMINALS, launch_command};
    #[test]
    fn target_paths() {
        let file = Path::new("/tmp/a b/main.rs");
        for name in TERMINALS.iter().chain(EDITORS) {
            let cmd = launch_command(name, Path::new("/Applications/Test.app"), file, false);
            assert_eq!(
                cmd.get_args().last().unwrap(),
                if TERMINALS.contains(name) {
                    file.parent().unwrap()
                } else {
                    file
                }
            );
            let cmd = launch_command(name, Path::new("/Applications/Test.app"), file, true);
            assert_eq!(cmd.get_args().last().unwrap(), file);
        }
    }
}
