// SPDX-License-Identifier: GPL-3.0-or-later
//! Dòng lệnh.

use std::io::Write;
use std::path::Path;

use clap::{Parser, Subcommand};

use crate::core::apply::{self, FONT_WEIGHT_KEY};
use crate::core::gtk4::{self, Gtk4Paths};
use crate::core::params::{check, parse_target, Effect, ParamError, Target, PARAMS};
use crate::core::preset::{self, PresetDirs};
use crate::core::store::Store;
use crate::core::values::{check_font_weight, parse_color, PipelineValues, Preset, DEFAULT_FONT_WEIGHT};

#[derive(Parser)]
#[command(name = "tahoe-glass", version, about = "Giao diện liquid glass kiểu macOS Tahoe cho GNOME")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand)]
pub enum Command {
    /// Áp dụng giao diện (lưu trạng thái cũ để hoàn tác)
    Apply {
        #[arg(long, default_value = "default")]
        preset: String,
    },
    /// Trả mọi thứ về trước lần apply đầu tiên
    Revert,
    /// In mọi tham số đang dùng
    Show,
    /// Đặt một tham số: set <glass|bar|all> <tham_số> <giá_trị>
    Set {
        target: String,
        param: String,
        #[arg(allow_hyphen_values = true)]
        value: String,
    },
    /// Độ đậm chữ: 100-900 hoặc tên (regular, semibold, bold, ...)
    Weight { value: String },
    /// Lưu, nạp, liệt kê preset
    Preset {
        #[command(subcommand)]
        action: PresetCommand,
    },
}

#[derive(Subcommand)]
pub enum PresetCommand {
    List,
    Load { name: String },
    Save { name: String },
    /// Xoá một preset đã lưu (không xoá được preset có sẵn)
    Delete { name: String },
}

pub const WEIGHT_NAMES: [(&str, u16); 9] = [
    ("ultralight", 100),
    ("thin", 200),
    ("light", 300),
    ("regular", 400),
    ("medium", 500),
    ("semibold", 600),
    ("bold", 700),
    ("heavy", 800),
    ("black", 900),
];

pub fn parse_weight(text: &str) -> Result<u16, String> {
    let lower = text.to_lowercase();
    if let Some((_, w)) = WEIGHT_NAMES.iter().find(|(n, _)| *n == lower) {
        return Ok(*w);
    }
    lower.parse::<i64>().ok().and_then(check_font_weight).ok_or_else(|| {
        let names: Vec<&str> = WEIGHT_NAMES.iter().map(|(n, _)| *n).collect();
        format!("Độ đậm không hợp lệ: '{text}'. Dùng số 100-900 hoặc: {}", names.join(", "))
    })
}

fn weight_label(w: u16) -> String {
    match WEIGHT_NAMES.iter().find(|(_, n)| *n == w) {
        Some((name, _)) => format!("{w} ({name})"),
        None => w.to_string(),
    }
}

fn current_weight(store: &dyn Store) -> Result<u16, apply::ApplyError> {
    Ok(store
        .read(FONT_WEIGHT_KEY)?
        .and_then(|t| t.trim().parse::<i64>().ok())
        .and_then(check_font_weight)
        .unwrap_or(DEFAULT_FONT_WEIGHT))
}

fn parse_number(text: &str) -> Result<f64, ParamError> {
    text.parse::<f64>().map_err(|_| ParamError::NotANumber(text.to_string()))
}

type Outcome = Result<(), Box<dyn std::error::Error>>;

fn show(store: &dyn Store, out: &mut dyn Write) -> Outcome {
    for warning in apply::warnings(store) {
        writeln!(out, "! {warning}")?;
    }
    let both: Vec<(Target, PipelineValues)> =
        Target::ALL.into_iter().map(|t| apply::read_values(store, t).map(|v| (t, v))).collect::<Result<_, _>>()?;
    for (t, values) in both {
        for (effect, title) in [(Effect::Refraction, "kính"), (Effect::Luminosity, "nền sau kính")] {
            writeln!(out, "[{}] {title}", t.name())?;
            for p in PARAMS.iter().filter(|p| p.effect == effect) {
                writeln!(out, "  {:<18} {:<8} {}", p.name, values.get(p.name), p.desc)?;
            }
            if effect == Effect::Refraction {
                let c = values.tint_color;
                let color = format!("({}, {}, {}, {})", c[0], c[1], c[2], c[3]);
                writeln!(out, "  {:<18} {color}  Màu phủ (r, g, b, a), mỗi số 0-1", "tint_color")?;
            }
        }
    }
    writeln!(out, "[font]\n  {:<18} {}", "weight", weight_label(current_weight(store)?))?;
    Ok(())
}

fn set(store: &dyn Store, target: &str, param: &str, value: &str, out: &mut dyn Write) -> Outcome {
    // "all" là cả hai vùng: popup lẫn bar và dock.
    let targets = if target == "all" { Target::ALL.to_vec() } else { vec![parse_target(target)?] };
    // Kiểm tên và giá trị trước khi đọc hay ghi bất cứ thứ gì.
    let color = if param == "tint_color" { Some(parse_color(value)?) } else { None };
    let number = if color.is_none() { Some(check(param, parse_number(value)?)?) } else { None };

    let mut changed = Vec::new();
    for t in &targets {
        let mut values = apply::read_values(store, *t)?;
        match (color, number) {
            (Some(c), _) => values.tint_color = c,
            (_, Some(n)) => values.set(param, n)?,
            _ => unreachable!("một trong hai luôn có"),
        }
        changed.push((*t, values));
    }
    for (t, values) in &changed {
        apply::write_values(store, *t, values)?;
    }
    let names: Vec<&str> = targets.iter().map(|t| t.name()).collect();
    writeln!(out, "đã đặt {} {param} = {value}", names.join("+"))?;
    Ok(())
}

fn execute(
    command: Command,
    store: &dyn Store,
    dirs: &PresetDirs,
    state_file: &Path,
    gtk4: &Gtk4Paths,
    out: &mut dyn Write,
) -> Outcome {
    match command {
        Command::Apply { preset: name } => {
            let preset = preset::load(dirs, &name)?;
            apply::apply(store, state_file, &preset)?;
            // App GTK4/libadwaita chỉ nhận theme (và nút đèn giao thông) qua ~/.config/gtk-4.0.
            match gtk4::link(gtk4, apply::theme_name(store)) {
                Ok(skipped) if !skipped.is_empty() => writeln!(
                    out,
                    "Giữ nguyên file của bạn trong {}: {}. App GTK4 sẽ không đổi theme đầy đủ.",
                    gtk4.config.display(),
                    skipped.join(", ")
                )?,
                Ok(_) => {}
                Err(e) => writeln!(out, "Không đặt được theme cho app GTK4: {e}")?,
            }
            writeln!(out, "Đã áp dụng preset '{name}'. Đăng xuất rồi đăng nhập lại nếu extension vừa được bật lần đầu.")?;
        }
        Command::Revert => {
            apply::revert(store, state_file)?;
            gtk4::unlink(gtk4)?;
            writeln!(out, "Đã hoàn tác về trạng thái trước khi áp dụng.")?;
        }
        Command::Show => show(store, out)?,
        Command::Set { target, param, value } => set(store, &target, &param, &value, out)?,
        Command::Weight { value } => {
            let w = parse_weight(&value)?;
            store.write(FONT_WEIGHT_KEY, &w.to_string())?;
            writeln!(out, "đã đặt weight = {}", weight_label(w))?;
        }
        Command::Preset { action } => match action {
            PresetCommand::List => {
                for name in preset::list(dirs) {
                    writeln!(out, "{name}")?;
                }
            }
            PresetCommand::Load { name } => {
                let preset = preset::load(dirs, &name)?;
                apply::write_preset(store, &preset)?;
                writeln!(out, "đã nạp preset '{name}'")?;
            }
            PresetCommand::Delete { name } => {
                preset::delete(dirs, &name)?;
                writeln!(out, "đã xoá preset '{name}'")?;
            }
            PresetCommand::Save { name } => {
                let preset = Preset {
                    glass: apply::read_values(store, Target::Glass)?,
                    bar: apply::read_values(store, Target::Bar)?,
                    font_weight: current_weight(store)?,
                };
                let path = preset::save(dirs, &name, &preset)?;
                writeln!(out, "đã lưu preset '{name}' vào {}", path.display())?;
            }
        },
    }
    Ok(())
}

/// Chạy một lệnh. Trả mã thoát: 0 thành công, 1 lỗi (in một dòng ra `err`).
pub fn run(
    command: Command,
    store: &dyn Store,
    dirs: &PresetDirs,
    state_file: &Path,
    gtk4: &Gtk4Paths,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    match execute(command, store, dirs, state_file, gtk4, out) {
        Ok(()) => 0,
        Err(e) => {
            let _ = writeln!(err, "Lỗi: {e}");
            1
        }
    }
}
