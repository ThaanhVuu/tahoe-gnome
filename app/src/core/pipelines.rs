// SPDX-License-Identifier: GPL-3.0-or-later
//! Khoá `pipelines` của Blur my Shell (GVariant `a{sa{sv}}`) <-> `PipelineValues`.
//! Đây là module duy nhất biết cấu trúc dữ liệu của Blur my Shell.

use glib::prelude::*;
use glib::{Variant, VariantDict, VariantTy};

use super::params::{Effect, Target, PARAMS};
use super::values::PipelineValues;

const ENTRY_TYPE: &str = "{sa{sv}}";
const ALL_TYPE: &str = "a{sa{sv}}";

#[derive(thiserror::Error, Debug)]
pub enum PipelineError {
    #[error("Không đọc được cấu hình pipelines của Blur my Shell: {0}")]
    Parse(String),
}

pub fn pipeline_id(t: Target) -> &'static str {
    match t {
        Target::Glass => "pipeline_tahoe_glass",
        Target::Bar => "pipeline_tahoe_bar",
    }
}

fn display_name(t: Target) -> &'static str {
    match t {
        Target::Glass => "Tahoe Glass",
        Target::Bar => "Tahoe Bar",
    }
}

fn effect_type(e: Effect) -> &'static str {
    match e {
        Effect::Luminosity => "luminosity",
        Effect::Refraction => "refraction",
    }
}

fn effect_id(t: Target, e: Effect) -> String {
    format!("effect_tahoe_{}_{}", t.name(), effect_type(e))
}

/// Tham số không hiện trong giao diện nhưng effect vẫn cần (bị bo góc chặn nên cố định).
fn hidden(t: Target) -> [(&'static str, f64); 3] {
    match t {
        Target::Glass => [("edge_size", 48.0), ("rim_width", 4.0), ("shadow", 0.0)],
        Target::Bar => [("edge_size", 20.0), ("rim_width", 2.0), ("shadow", 0.0)],
    }
}

/// Chuỗi rỗng (khoá chưa đặt) cho ra dict rỗng.
pub fn parse(text: &str) -> Result<Variant, PipelineError> {
    let text = text.trim();
    if text.is_empty() {
        let entry = VariantTy::new(ENTRY_TYPE).expect("valid type");
        return Ok(Variant::array_from_iter_with_type(entry, std::iter::empty::<Variant>()));
    }
    let ty = VariantTy::new(ALL_TYPE).expect("valid type");
    Variant::parse(Some(ty), text).map_err(|e| PipelineError::Parse(e.to_string()))
}

/// Văn bản mà `dconf write` nhận.
pub fn print(v: &Variant) -> String {
    v.print(true).to_string()
}

pub fn pipeline_ids(all: &Variant) -> Vec<String> {
    all.iter().filter_map(|e| e.child_value(0).str().map(str::to_string)).collect()
}

pub fn pipeline(all: &Variant, id: &str) -> Option<Variant> {
    all.iter().find(|e| e.child_value(0).str() == Some(id)).map(|e| e.child_value(1))
}

/// Tra một khoá trong dict `a{sv}`, trả giá trị đã mở hộp.
pub fn lookup(dict: &Variant, key: &str) -> Option<Variant> {
    VariantDict::new(Some(dict)).lookup_value(key, None)
}

fn str_of(dict: &Variant, key: &str) -> String {
    lookup(dict, key).and_then(|v| v.str().map(str::to_string)).unwrap_or_default()
}

/// Danh sách effect (mỗi cái là dict `a{sv}`) của một pipeline.
pub fn effects(pipeline: &Variant) -> Vec<Variant> {
    lookup(pipeline, "effects")
        .map(|list| list.iter().filter_map(|boxed| boxed.as_variant()).collect())
        .unwrap_or_default()
}

/// Blur my Shell lưu số khi thì nguyên khi thì thực.
pub fn num(v: &Variant) -> Option<f64> {
    v.get::<f64>()
        .or_else(|| v.get::<i32>().map(f64::from))
        .or_else(|| v.get::<i64>().map(|n| n as f64))
        .or_else(|| v.get::<u32>().map(f64::from))
}

fn color(v: &Variant) -> Option<[f64; 4]> {
    if !v.type_().is_tuple() || v.n_children() != 4 {
        return None;
    }
    let mut out = [0.0; 4];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = num(&v.child_value(i))?;
    }
    Some(out)
}

/// Blur my Shell không dùng thẳng giá trị lưu `x` của độ sáng và độ rực: nó tính hệ số
/// `3 * (1 / (1 - (x/2)^2) - 1)` (luminosity.js). App cho người dùng đặt hệ số thật và quy đổi.
fn is_curved(bms_key: &str) -> bool {
    matches!(bms_key, "brightness_multiplicator" | "saturation_multiplicator")
}

/// Hệ số thật -> giá trị lưu.
fn to_bms(factor: f64) -> f64 {
    2.0 * (1.0 - 1.0 / (factor.max(0.0) / 3.0 + 1.0)).sqrt()
}

/// Giá trị lưu -> hệ số thật, làm tròn để đọc lại ra đúng số đã đặt.
fn from_bms(stored: f64) -> f64 {
    let x = stored.clamp(0.0, 1.999);
    let factor = 3.0 * (1.0 / (1.0 - (x / 2.0).powi(2)) - 1.0);
    (factor * 1e6).round() / 1e6
}

fn managed(t: Target, e: Effect, values: &PipelineValues) -> Vec<(&'static str, Variant)> {
    let mut out: Vec<(&'static str, Variant)> = PARAMS
        .iter()
        .filter(|p| p.effect == e)
        .map(|p| {
            let value = values.get(p.name);
            (p.bms_key, if is_curved(p.bms_key) { to_bms(value) } else { value }.to_variant())
        })
        .collect();
    if e == Effect::Refraction {
        let c = values.tint_color;
        out.push(("tint_color", (c[0], c[1], c[2], c[3]).to_variant()));
        out.extend(hidden(t).into_iter().map(|(k, v)| (k, v.to_variant())));
    }
    out
}

fn build_effect(t: Target, e: Effect, existing: Option<&Variant>, values: &PipelineValues) -> Variant {
    let params = VariantDict::new(existing.and_then(|fx| lookup(fx, "params")).as_ref());
    for (key, value) in managed(t, e, values) {
        params.insert_value(key, &value);
    }
    let effect = VariantDict::new(existing);
    effect.insert_value("type", &effect_type(e).to_variant());
    effect.insert_value("id", &effect_id(t, e).to_variant());
    effect.insert_value("params", &params.end());
    effect.end()
}

/// Ghi `values` vào pipeline của mình. Pipeline khác, effect khác và khoá khác giữ nguyên.
pub fn upsert(all: &Variant, t: Target, values: &PipelineValues) -> Variant {
    let id = pipeline_id(t);
    let existing = pipeline(all, id);
    let mut fx = existing.as_ref().map(effects).unwrap_or_default();
    let position = |fx: &[Variant], e: Effect| {
        let wanted = effect_id(t, e);
        fx.iter().position(|v| str_of(v, "id") == wanted)
    };

    match position(&fx, Effect::Luminosity) {
        Some(i) => fx[i] = build_effect(t, Effect::Luminosity, Some(&fx[i]), values),
        None => {
            let at = position(&fx, Effect::Refraction).unwrap_or(0);
            fx.insert(at, build_effect(t, Effect::Luminosity, None, values));
        }
    }
    match position(&fx, Effect::Refraction) {
        Some(i) => fx[i] = build_effect(t, Effect::Refraction, Some(&fx[i]), values),
        None => {
            let at = position(&fx, Effect::Luminosity).map_or(fx.len(), |i| i + 1);
            fx.insert(at, build_effect(t, Effect::Refraction, None, values));
        }
    }

    let dict = VariantDict::new(existing.as_ref());
    if existing.is_none() {
        dict.insert_value("name", &display_name(t).to_variant());
    }
    let boxed = fx.iter().map(Variant::from_variant);
    dict.insert_value("effects", &Variant::array_from_iter_with_type(VariantTy::VARIANT, boxed));
    put(all, id, &dict.end())
}

/// Thay pipeline `id` nếu đã có, không thì thêm vào cuối. Pipeline khác giữ nguyên.
fn put(all: &Variant, id: &str, body: &Variant) -> Variant {
    let new_entry = Variant::from_dict_entry(&id.to_variant(), body);
    let mut replaced = false;
    let mut entries: Vec<Variant> = all
        .iter()
        .map(|entry| {
            if entry.child_value(0).str() == Some(id) {
                replaced = true;
                new_entry.clone()
            } else {
                entry
            }
        })
        .collect();
    if !replaced {
        entries.push(new_entry);
    }
    let entry_ty = VariantTy::new(ENTRY_TYPE).expect("valid type");
    Variant::array_from_iter_with_type(entry_ty, entries)
}

/// Pipeline cho nền cửa sổ app (sidebar kính). Cố định, không chỉnh được trong app: chỉ làm mờ
/// đều. Khúc xạ ở đây cho vệt cầu vồng ở mép cửa sổ và chữ phía sau đọc được xuyên qua sidebar.
pub const WINDOW_PIPELINE_ID: &str = "pipeline_tahoe_window";
const WINDOW_PIPELINE: &str = "{'name': <'Tahoe Window'>, 'effects': <[<{'type': <'dual_kawase_blur'>, \
    'id': <'effect_tahoe_window_blur'>, 'params': <{'unscaled_radius': <60>, 'brightness': <0.8>}>}>]>}";

pub fn upsert_window(all: &Variant) -> Variant {
    let ty = VariantTy::new("a{sv}").expect("valid type");
    let body = Variant::parse(Some(ty), WINDOW_PIPELINE).expect("valid literal");
    put(all, WINDOW_PIPELINE_ID, &body)
}

/// Thêm những pipeline có trong `defaults` mà `all` thiếu. Blur my Shell coi cả khoá là hỏng
/// (và bỏ qua mọi pipeline trong đó) nếu thiếu `pipeline_default`.
pub fn with_defaults(all: &Variant, defaults: &Variant) -> Variant {
    let have = pipeline_ids(all);
    let missing: Vec<Variant> = defaults
        .iter()
        .filter(|entry| entry.child_value(0).str().is_some_and(|id| !have.iter().any(|h| h == id)))
        .collect();
    if missing.is_empty() {
        return all.clone();
    }
    let entry_ty = VariantTy::new(ENTRY_TYPE).expect("valid type");
    Variant::array_from_iter_with_type(entry_ty, missing.into_iter().chain(all.iter()))
}

/// `None` nếu pipeline của mình chưa tồn tại (chưa `apply`).
pub fn read(all: &Variant, t: Target) -> Option<PipelineValues> {
    let fx = effects(&pipeline(all, pipeline_id(t))?);
    let params_of = |e: Effect| {
        let wanted = effect_id(t, e);
        fx.iter().find(|v| str_of(v, "id") == wanted).and_then(|v| lookup(v, "params"))
    };
    let luminosity = params_of(Effect::Luminosity);
    let refraction = params_of(Effect::Refraction);

    let mut values = PipelineValues::defaults();
    for p in PARAMS {
        let source = match p.effect {
            Effect::Luminosity => &luminosity,
            Effect::Refraction => &refraction,
        };
        if let Some(n) = source.as_ref().and_then(|d| lookup(d, p.bms_key)).and_then(|v| num(&v)) {
            let value = if is_curved(p.bms_key) { from_bms(n).clamp(p.min, p.max) } else { n };
            values.params.insert(p.name.to_string(), value);
        }
    }
    if let Some(c) = refraction.as_ref().and_then(|d| lookup(d, "tint_color")).and_then(|v| color(&v)) {
        values.tint_color = c;
    }
    Some(values)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../../tests/data/pipelines-sample.txt");

    fn empty() -> Variant {
        parse("").unwrap()
    }

    fn sample_values() -> PipelineValues {
        let mut v = PipelineValues::defaults();
        v.set("reach", 36.0).unwrap();
        v.set("brightness", 0.95).unwrap();
        v.set("fresnel_angle", -45.0).unwrap();
        v.tint_color = [0.12, 0.12, 0.15, 1.0];
        v
    }

    fn effects_of(all: &Variant, t: Target) -> Vec<(String, String, Variant)> {
        let p = pipeline(all, pipeline_id(t)).expect("pipeline exists");
        effects(&p)
            .into_iter()
            .map(|e| (str_of(&e, "type"), str_of(&e, "id"), lookup(&e, "params").unwrap()))
            .collect()
    }

    #[test]
    fn upsert_into_empty_creates_both_effects_in_order() {
        let all = upsert(&empty(), Target::Glass, &sample_values());
        let fx = effects_of(&all, Target::Glass);
        assert_eq!(fx.len(), 2);
        assert_eq!((fx[0].0.as_str(), fx[0].1.as_str()), ("luminosity", "effect_tahoe_glass_luminosity"));
        assert_eq!((fx[1].0.as_str(), fx[1].1.as_str()), ("refraction", "effect_tahoe_glass_refraction"));
        let p = pipeline(&all, "pipeline_tahoe_glass").unwrap();
        assert_eq!(str_of(&p, "name"), "Tahoe Glass");
    }

    #[test]
    fn upsert_window_adds_a_plain_blur_pipeline_and_is_idempotent() {
        let before = parse(SAMPLE).unwrap();
        let once = upsert_window(&before);
        let p = pipeline(&once, WINDOW_PIPELINE_ID).expect("window pipeline");
        let fx = effects(&p);
        assert_eq!(fx.len(), 1);
        assert_eq!(str_of(&fx[0], "type"), "dual_kawase_blur");
        assert_eq!(pipeline_ids(&once).len(), pipeline_ids(&before).len() + 1);
        assert_eq!(print(&upsert_window(&once)), print(&once));
    }

    #[test]
    fn upsert_keeps_other_pipelines_byte_identical() {
        let before = parse(SAMPLE).unwrap();
        let after = upsert(&before, Target::Glass, &sample_values());
        let ids = pipeline_ids(&before);
        assert!(ids.len() >= 5);
        for id in &ids {
            assert_eq!(
                pipeline(&before, id).unwrap().print(true),
                pipeline(&after, id).unwrap().print(true),
                "{id} changed"
            );
        }
        assert_eq!(pipeline_ids(&after).len(), ids.len() + 1);
    }

    #[test]
    fn read_after_upsert_roundtrips() {
        let v = sample_values();
        for t in Target::ALL {
            assert_eq!(read(&upsert(&empty(), t, &v), t), Some(v.clone()));
        }
    }

    #[test]
    fn printed_text_parses_back() {
        let all = upsert(&parse(SAMPLE).unwrap(), Target::Bar, &sample_values());
        let again = parse(&print(&all)).unwrap();
        assert_eq!(read(&again, Target::Bar), Some(sample_values()));
        assert_eq!(print(&empty()), "@a{sa{sv}} {}");
    }

    #[test]
    fn brightness_written_under_bms_name() {
        let all = upsert(&empty(), Target::Glass, &sample_values());
        let fx = effects_of(&all, Target::Glass);
        // 0.95 là hệ số thật; giá trị lưu cho Blur my Shell đã qua quy đổi (xem test bên dưới).
        let stored = num(&lookup(&fx[0].2, "brightness_multiplicator").unwrap()).unwrap();
        assert!((stored - 0.9813).abs() < 1e-3, "{stored}");
        assert!(lookup(&fx[0].2, "brightness").is_none());
        assert!(lookup(&fx[1].2, "brightness_multiplicator").is_none());
    }

    #[test]
    fn upsert_preserves_foreign_effect_and_foreign_param() {
        let text = "{'pipeline_tahoe_glass': {'name': <'Mine'>, 'effects': <[\
            <{'type': <'refraction'>, 'id': <'effect_tahoe_glass_refraction'>, 'params': <{'corner_radius': <12>, 'reach': <5>}>}>, \
            <{'type': <'noise'>, 'id': <'effect_x_noise'>, 'params': <{'noise': <0.1>}>}>]>}}";
        let all = upsert(&parse(text).unwrap(), Target::Glass, &sample_values());
        let fx = effects_of(&all, Target::Glass);
        let kinds: Vec<&str> = fx.iter().map(|e| e.0.as_str()).collect();
        assert_eq!(kinds, ["luminosity", "refraction", "noise"]);
        assert_eq!(num(&lookup(&fx[1].2, "corner_radius").unwrap()), Some(12.0));
        assert_eq!(num(&lookup(&fx[1].2, "reach").unwrap()), Some(36.0));
        assert_eq!(num(&lookup(&fx[2].2, "noise").unwrap()), Some(0.1));
        let p = pipeline(&all, "pipeline_tahoe_glass").unwrap();
        assert_eq!(str_of(&p, "name"), "Mine");
    }

    #[test]
    fn fixed_hidden_params_written() {
        for (t, edge, rim) in [(Target::Glass, 48.0, 4.0), (Target::Bar, 20.0, 2.0)] {
            let fx = effects_of(&upsert(&empty(), t, &sample_values()), t);
            assert_eq!(num(&lookup(&fx[1].2, "edge_size").unwrap()), Some(edge));
            assert_eq!(num(&lookup(&fx[1].2, "rim_width").unwrap()), Some(rim));
            assert_eq!(num(&lookup(&fx[1].2, "shadow").unwrap()), Some(0.0));
        }
    }

    #[test]
    fn reads_integers_and_mixed_tuples_from_bms() {
        let text = "{'pipeline_tahoe_bar': {'name': <'B'>, 'effects': <[\
            <{'type': <'refraction'>, 'id': <'effect_tahoe_bar_refraction'>, 'params': <{'strength': <1>, 'tint_color': <(1, 0, 0, 0.5)>}>}>]>}}";
        let v = read(&parse(text).unwrap(), Target::Bar).unwrap();
        assert_eq!(v.get("strength"), 1.0);
        assert_eq!(v.tint_color, [1.0, 0.0, 0.0, 0.5]);
        assert_eq!(v.get("brightness"), 1.0);
    }

    #[test]
    fn parse_empty_string_is_empty_dict() {
        assert_eq!(pipeline_ids(&parse("").unwrap()).len(), 0);
        assert_eq!(pipeline_ids(&parse("  \n").unwrap()).len(), 0);
    }

    #[test]
    fn parse_garbage_is_error() {
        assert!(parse("{ not a variant").is_err());
        assert!(parse("'a string'").is_err());
        assert!(parse("42").is_err());
    }

    #[test]
    fn read_missing_pipeline_is_none() {
        assert_eq!(read(&parse(SAMPLE).unwrap(), Target::Glass), None);
        assert_eq!(read(&empty(), Target::Bar), None);
    }

    #[test]
    fn with_defaults_adds_missing_pipelines_and_keeps_existing() {
        let defaults = parse("{'pipeline_default': {'name': <'Default'>, 'effects': <@av []>}, 'pipeline_x': {'name': <'Stock X'>, 'effects': <@av []>}}").unwrap();
        let mine = upsert(&parse("{'pipeline_x': {'name': <'My X'>, 'effects': <@av []>}}").unwrap(), Target::Glass, &sample_values());
        let merged = with_defaults(&mine, &defaults);
        let mut ids = pipeline_ids(&merged);
        ids.sort();
        assert_eq!(ids, ["pipeline_default", "pipeline_tahoe_glass", "pipeline_x"]);
        assert_eq!(str_of(&pipeline(&merged, "pipeline_x").unwrap(), "name"), "My X");
        assert_eq!(read(&merged, Target::Glass), Some(sample_values()));
        // Đã đủ thì không đổi gì.
        assert_eq!(print(&with_defaults(&merged, &defaults)), print(&merged));
    }

    /// Hệ số Blur my Shell thật sự dùng cho giá trị lưu `x` (luminosity.js).
    fn bms_factor(x: f64) -> f64 {
        3.0 * (1.0 / (1.0 - (x / 2.0).powi(2)) - 1.0)
    }

    #[test]
    fn brightness_and_saturation_are_true_multipliers() {
        // Blur my Shell biến giá trị lưu x thành hệ số 3*(1/(1-(x/2)^2)-1). App phải lưu x sao cho
        // hệ số ra đúng con số người dùng đặt: "0.5" là tối đúng một nửa.
        for (name, key) in [("brightness", "brightness_multiplicator"), ("saturation", "saturation_multiplicator")] {
            for wanted in [0.0, 0.25, 0.5, 1.0, 1.25, 2.0] {
                let mut v = PipelineValues::defaults();
                v.set(name, wanted).unwrap();
                let all = upsert(&empty(), Target::Glass, &v);
                let stored = num(&lookup(&effects_of(&all, Target::Glass)[0].2, key).unwrap()).unwrap();
                assert!((bms_factor(stored) - wanted).abs() < 1e-9, "{name} {wanted}: lưu {stored}");
                assert_eq!(read(&all, Target::Glass).unwrap().get(name), wanted, "{name} {wanted}");
            }
        }
        // 1.0 phải được lưu đúng 1.0, và các tham số khác không bị quy đổi.
        let mut v = PipelineValues::defaults();
        v.set("contrast", 0.8).unwrap();
        let fx = effects_of(&upsert(&empty(), Target::Glass, &v), Target::Glass);
        assert_eq!(num(&lookup(&fx[0].2, "brightness_multiplicator").unwrap()), Some(1.0));
        assert_eq!(num(&lookup(&fx[0].2, "contrast").unwrap()), Some(0.8));
    }

    #[test]
    fn reading_a_maxed_out_bms_value_clamps_to_our_range() {
        let text = "{'pipeline_tahoe_glass': {'name': <'G'>, 'effects': <[\
            <{'type': <'luminosity'>, 'id': <'effect_tahoe_glass_luminosity'>, 'params': <{'brightness_multiplicator': <2.0>, 'saturation_multiplicator': <1.999>}>}>]>}}";
        let v = read(&parse(text).unwrap(), Target::Glass).unwrap();
        assert_eq!(v.get("brightness"), 2.0);
        assert_eq!(v.get("saturation"), 3.0);
    }
}
