// SPDX-License-Identifier: GPL-3.0-or-later
//! Bảng tham số kính: tên của mình, tên thật trong Blur my Shell, khoảng giá trị.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Glass,
    Bar,
}

impl Target {
    pub const ALL: [Target; 2] = [Target::Glass, Target::Bar];

    pub fn name(self) -> &'static str {
        match self {
            Target::Glass => "glass",
            Target::Bar => "bar",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Effect {
    Refraction,
    Luminosity,
}

#[derive(Debug)]
pub struct ParamSpec {
    pub name: &'static str,
    pub effect: Effect,
    /// Tên khoá trong `params` của effect bên Blur my Shell.
    pub bms_key: &'static str,
    pub min: f64,
    pub max: f64,
    pub default: f64,
    pub desc: &'static str,
}

#[derive(thiserror::Error, Debug, PartialEq)]
pub enum ParamError {
    #[error("Tên tham số không tồn tại: '{name}'.{}", hint.as_ref().map(|h| format!(" Ý bạn là '{h}'?")).unwrap_or_default())]
    Unknown { name: String, hint: Option<String> },
    #[error("Giá trị của '{name}' phải nằm trong khoảng {min} đến {max}")]
    OutOfRange { name: String, min: f64, max: f64 },
    #[error("Giá trị không hợp lệ: '{0}' (cần số, dùng dấu chấm thập phân)")]
    NotANumber(String),
    #[error("Vùng không hợp lệ: '{0}' (chỉ nhận glass hoặc bar)")]
    BadTarget(String),
    #[error("Màu không hợp lệ: '{0}' (cần dạng \"(r, g, b, a)\", mỗi số từ 0 đến 1)")]
    BadColor(String),
}

const fn r(name: &'static str, min: f64, max: f64, default: f64, desc: &'static str) -> ParamSpec {
    ParamSpec { name, effect: Effect::Refraction, bms_key: name, min, max, default, desc }
}

const fn l(
    name: &'static str,
    bms_key: &'static str,
    min: f64,
    max: f64,
    default: f64,
    desc: &'static str,
) -> ParamSpec {
    ParamSpec { name, effect: Effect::Luminosity, bms_key, min, max, default, desc }
}

pub const PARAMS: &[ParamSpec] = &[
    r("blur_radius", 0.0, 48.0, 3.0, "Độ mờ nền trong kính: 0 trong suốt, cao thì đục"),
    r("strength", 0.0, 1.0, 1.0, "Độ mạnh bẻ cong nền ở mép: 0 tắt, 1 tối đa"),
    r("reach", 0.0, 500.0, 0.0, "Bẻ cong lan sâu vào trong bao nhiêu px (núm liquid chính)"),
    r("falloff", 0.25, 20.0, 1.25, "Độ dày kính: đổi hình dạng đường cong bẻ nền"),
    r("refraction_style", 0.0, 1.0, 0.0, "Kiểu bẻ: 0 Liquid Glass gốc, 1 thấu kính Snell"),
    r("rgb_fringing", 0.0, 1.0, 0.13, "Viền cầu vồng đỏ/xanh ở mép"),
    r("backdrop_zoom", 0.1, 4.0, 1.0, "Phóng to nền sau kính (1 là giữ nguyên)"),
    r("gloss", 0.0, 1.0, 1.0, "Độ sáng vành highlight ở mép (0 là tắt)"),
    r("specular_strength", 0.0, 1.0, 0.1, "Vệt chói phản chiếu thêm trên vành"),
    r("fresnel_angle", -180.0, 180.0, 0.0, "Hướng sáng của vành: 0 trên, 180 dưới"),
    r("fresnel_width", 0.5, 6.0, 1.5, "Độ dày vành highlight"),
    r("edge_glow", 0.0, 1.0, 0.5, "Mép kính bắt màu nền (nền sáng thành viền trắng)"),
    r("edge_shadow", 0.0, 1.0, 0.7, "Đường viền tối mảnh ở hai cạnh bên"),
    r("tint", 0.0, 1.0, 0.1, "Phủ màu đặc, làm mất độ trong (đậm = tint x alpha màu)"),
    l("brightness", "brightness_multiplicator", 0.0, 2.0, 1.0, "Nhân độ sáng nền: hệ số thật, 1 giữ nguyên, 0.5 tối một nửa"),
    l("contrast", "contrast", 0.0, 2.0, 1.0, "Nén tương phản nền: dưới 1 kéo trắng/đen về gần nhau"),
    l("contrast_center", "contrast_center", 0.0, 1.0, 0.5, "Điểm mà contrast kéo về: thấp thì nền dồn về tối"),
    l("brightness_shift", "brightness_shift", -1.0, 1.0, 0.0, "Cộng/trừ thẳng độ sáng nền"),
    l("saturation", "saturation_multiplicator", 0.0, 3.0, 1.0, "Độ rực màu nền: hệ số thật, 1 giữ nguyên, 0 là xám"),
];

/// Khoảng cách Levenshtein, dùng để gợi ý tên gần đúng.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cur = row[j + 1];
            row[j + 1] = (prev + usize::from(ca != *cb)).min(row[j] + 1).min(cur + 1);
            prev = cur;
        }
    }
    row[b.len()]
}

pub fn spec(name: &str) -> Result<&'static ParamSpec, ParamError> {
    if let Some(p) = PARAMS.iter().find(|p| p.name == name) {
        return Ok(p);
    }
    let hint = PARAMS
        .iter()
        .map(|p| (distance(name, p.name), p.name))
        .filter(|(d, _)| *d <= 2)
        .min()
        .map(|(_, n)| n.to_string());
    Err(ParamError::Unknown { name: name.to_string(), hint })
}

pub fn check(name: &str, value: f64) -> Result<f64, ParamError> {
    let p = spec(name)?;
    if !value.is_finite() {
        return Err(ParamError::NotANumber(value.to_string()));
    }
    if value < p.min || value > p.max {
        return Err(ParamError::OutOfRange { name: name.to_string(), min: p.min, max: p.max });
    }
    Ok(value)
}

pub fn parse_target(s: &str) -> Result<Target, ParamError> {
    Target::ALL
        .into_iter()
        .find(|t| t.name() == s)
        .ok_or_else(|| ParamError::BadTarget(s.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn has_19_params_with_unique_names() {
        assert_eq!(PARAMS.len(), 19);
        let names: BTreeSet<_> = PARAMS.iter().map(|p| p.name).collect();
        assert_eq!(names.len(), 19);
    }

    #[test]
    fn brightness_maps_to_bms_name() {
        assert_eq!(spec("brightness").unwrap().bms_key, "brightness_multiplicator");
        assert_eq!(spec("saturation").unwrap().bms_key, "saturation_multiplicator");
        assert_eq!(spec("reach").unwrap().bms_key, "reach");
    }

    #[test]
    fn unknown_name_suggests_nearest() {
        match spec("brightnes") {
            Err(ParamError::Unknown { hint, .. }) => assert_eq!(hint.as_deref(), Some("brightness")),
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn far_off_name_has_no_hint() {
        match spec("zzzzzzzz") {
            Err(ParamError::Unknown { hint, .. }) => assert_eq!(hint, None),
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn removed_params_are_unknown() {
        for n in ["edge_size", "rim_width", "shadow"] {
            assert!(spec(n).is_err(), "{n} should be unknown");
        }
    }

    #[test]
    fn check_rejects_out_of_range_and_nan() {
        assert!(matches!(check("strength", 1.5), Err(ParamError::OutOfRange { .. })));
        assert!(matches!(check("strength", f64::NAN), Err(ParamError::NotANumber(_))));
        assert!(matches!(check("strength", f64::INFINITY), Err(ParamError::NotANumber(_))));
        assert_eq!(check("fresnel_angle", -45.0).unwrap(), -45.0);
        assert_eq!(check("blur_radius", 48.0).unwrap(), 48.0);
    }

    #[test]
    fn defaults_are_inside_their_ranges() {
        for p in PARAMS {
            assert!(p.min <= p.default && p.default <= p.max, "{}", p.name);
        }
    }

    #[test]
    fn parse_target_accepts_only_glass_and_bar() {
        assert_eq!(parse_target("glass").unwrap(), Target::Glass);
        assert_eq!(parse_target("bar").unwrap(), Target::Bar);
        assert!(matches!(parse_target("all"), Err(ParamError::BadTarget(_))));
    }
}
