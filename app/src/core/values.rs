// SPDX-License-Identifier: GPL-3.0-or-later
//! Giá trị của một pipeline và của cả một preset.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::params::{check, spec, ParamError, Target, PARAMS};

/// Màu phủ mặc định của Blur my Shell.
const DEFAULT_TINT_COLOR: [f64; 4] = [0.71373, 0.71373, 0.71373, 1.0];
pub const DEFAULT_FONT_WEIGHT: u16 = 600;

fn default_tint_color() -> [f64; 4] {
    DEFAULT_TINT_COLOR
}

fn default_font_weight() -> u16 {
    DEFAULT_FONT_WEIGHT
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PipelineValues {
    /// Khoá là tên tham số của mình (xem `params::PARAMS`).
    #[serde(default)]
    pub params: BTreeMap<String, f64>,
    #[serde(default = "default_tint_color")]
    pub tint_color: [f64; 4],
}

impl Default for PipelineValues {
    fn default() -> Self {
        Self::defaults()
    }
}

impl PipelineValues {
    pub fn defaults() -> Self {
        Self {
            params: PARAMS.iter().map(|p| (p.name.to_string(), p.default)).collect(),
            tint_color: DEFAULT_TINT_COLOR,
        }
    }

    pub fn set(&mut self, name: &str, value: f64) -> Result<(), ParamError> {
        let value = check(name, value)?;
        self.params.insert(name.to_string(), value);
        Ok(())
    }

    /// Giá trị hiện tại; tham số chưa đặt thì trả mặc định. Tên lạ trả 0.
    pub fn get(&self, name: &str) -> f64 {
        self.params
            .get(name)
            .copied()
            .or_else(|| spec(name).ok().map(|p| p.default))
            .unwrap_or(0.0)
    }

    /// Kiểm mọi giá trị và điền mặc định cho tham số thiếu.
    pub fn normalized(self) -> Result<Self, ParamError> {
        let mut out = Self::defaults();
        for (name, value) in &self.params {
            out.set(name, *value)?;
        }
        out.tint_color = check_color(self.tint_color)?;
        Ok(out)
    }
}

fn check_color(c: [f64; 4]) -> Result<[f64; 4], ParamError> {
    if c.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v)) {
        Ok(c)
    } else {
        Err(ParamError::BadColor(format!("({}, {}, {}, {})", c[0], c[1], c[2], c[3])))
    }
}

/// Nhận "(r, g, b, a)" hoặc "r,g,b,a".
pub fn parse_color(s: &str) -> Result<[f64; 4], ParamError> {
    let bad = || ParamError::BadColor(s.to_string());
    let inner = s.trim().trim_start_matches('(').trim_end_matches(')');
    let parts: Vec<f64> = inner
        .split(',')
        .map(|p| p.trim().parse::<f64>())
        .collect::<Result<_, _>>()
        .map_err(|_| bad())?;
    let arr: [f64; 4] = parts.try_into().map_err(|_| bad())?;
    check_color(arr).map_err(|_| bad())
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preset {
    #[serde(default)]
    pub glass: PipelineValues,
    #[serde(default)]
    pub bar: PipelineValues,
    #[serde(default = "default_font_weight")]
    pub font_weight: u16,
}

impl Preset {
    pub fn defaults() -> Self {
        Self {
            glass: PipelineValues::defaults(),
            bar: PipelineValues::defaults(),
            font_weight: DEFAULT_FONT_WEIGHT,
        }
    }

    pub fn values(&self, t: Target) -> &PipelineValues {
        match t {
            Target::Glass => &self.glass,
            Target::Bar => &self.bar,
        }
    }

    pub fn values_mut(&mut self, t: Target) -> &mut PipelineValues {
        match t {
            Target::Glass => &mut self.glass,
            Target::Bar => &mut self.bar,
        }
    }
}

/// Độ đậm chữ hợp lệ: 100 đến 900.
pub fn check_font_weight(w: i64) -> Option<u16> {
    (100..=900).contains(&w).then_some(w as u16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_cover_every_param() {
        let v = PipelineValues::defaults();
        assert_eq!(v.params.len(), PARAMS.len());
        assert_eq!(v.get("strength"), 1.0);
        assert_eq!(v.get("reach"), 0.0);
    }

    #[test]
    fn set_validates_name_and_range() {
        let mut v = PipelineValues::defaults();
        v.set("reach", 36.0).unwrap();
        assert_eq!(v.get("reach"), 36.0);
        assert!(v.set("strength", 9.0).is_err());
        assert!(v.set("edge_size", 1.0).is_err());
        assert_eq!(v.get("strength"), 1.0);
    }

    #[test]
    fn normalized_fills_missing_and_rejects_bad() {
        let mut v = PipelineValues::defaults();
        v.params.remove("gloss");
        let n = v.clone().normalized().unwrap();
        assert_eq!(n.get("gloss"), 1.0);

        v.params.insert("edge_size".into(), 10.0);
        assert!(v.clone().normalized().is_err());

        let mut w = PipelineValues::defaults();
        w.params.insert("strength".into(), 9.0);
        assert!(w.normalized().is_err());

        let mut c = PipelineValues::defaults();
        c.tint_color = [2.0, 0.0, 0.0, 1.0];
        assert!(c.normalized().is_err());
    }

    #[test]
    fn parse_color_forms() {
        assert_eq!(parse_color("(0.1, 0.2, 0.3, 1)").unwrap(), [0.1, 0.2, 0.3, 1.0]);
        assert_eq!(parse_color("0.1,0.2,0.3,1").unwrap(), [0.1, 0.2, 0.3, 1.0]);
        assert!(parse_color("(2,0,0,1)").is_err());
        assert!(parse_color("0,5").is_err());
        assert!(parse_color("(a,b,c,d)").is_err());
        assert!(parse_color("").is_err());
    }

    #[test]
    fn preset_values_by_target() {
        let mut p = Preset::defaults();
        p.values_mut(Target::Bar).set("reach", 5.0).unwrap();
        assert_eq!(p.values(Target::Bar).get("reach"), 5.0);
        assert_eq!(p.values(Target::Glass).get("reach"), 0.0);
        assert_eq!(p.font_weight, 600);
    }
}
