use super::TEMPLATE;
use crate::app::paths::config_path;
use crate::app::{FAILED_EXIT, USAGE_EXIT};
use crate::config::{by_name, CTX_STYLE_NAMES, METRIC_NAMES};
use crate::json::{self, Syntax, Value};
use crate::messages;
use crate::os;
use alloc::string::String;
use alloc::vec::Vec;

pub(in crate::cli::app) fn choices(metrics: &str, ctx: &str) -> Option<(Vec<String>, String)> {
    let ctx = ctx.trim().to_lowercase();
    by_name(&CTX_STYLE_NAMES, &ctx)?;
    let mut names = Vec::new();
    if metrics.trim() != "none" {
        for name in metrics.split(',').map(|n| n.trim().to_lowercase()) {
            by_name(&METRIC_NAMES, &name)?;
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    Some((names, ctx))
}

pub(in crate::cli::app) fn applied(text: &str, metrics: &[String], ctx: &str) -> Option<String> {
    let mut raw = json::parse(text, Syntax::Commented).filter(Value::is_obj)?;
    let mut system = raw
        .get("system")
        .filter(|v| v.is_obj())
        .cloned()
        .unwrap_or(Value::Obj(Vec::new()));
    system.set("enabled", Value::Bool(!metrics.is_empty()));
    if !metrics.is_empty() {
        let list = metrics.iter().map(|m| Value::Str(m.clone())).collect();
        system.set("metrics", Value::Arr(list));
    }
    raw.set("system", system);
    raw.set("ctx_style", Value::Str(String::from(ctx)));
    Some(json::pretty(&raw))
}

pub(in crate::cli::app) fn configure(metrics: Option<&str>, ctx: Option<&str>) -> i32 {
    let Some((metrics, ctx)) = metrics.zip(ctx).and_then(|(m, c)| choices(m, c)) else {
        return os::fail(messages::BAD_CONFIGURE.text(), USAGE_EXIT);
    };
    let Some(path) = config_path() else {
        return os::fail(messages::NO_HOME.text(), FAILED_EXIT);
    };
    let text = os::read(&path)
        .and_then(|b| String::from_utf8(b).ok())
        .unwrap_or_else(|| String::from(TEMPLATE));
    let Some(next) = applied(&text, &metrics, &ctx) else {
        return os::fail(&messages::SETTINGS_INVALID.with(&[&path]), FAILED_EXIT);
    };
    if !os::write_atomic(&path, next.as_bytes()) {
        return os::fail(&messages::CANNOT_WRITE.with(&[&path]), FAILED_EXIT);
    }
    os::out(&messages::CONFIG_WRITTEN.with(&[&path]));
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_choices_are_read_and_checked() {
        let (m, c) = choices("RAM, cpu,ram", "Compact").unwrap();
        assert_eq!(m, ["ram", "cpu"]);
        assert_eq!(c, "compact");
        assert_eq!(choices("none", "full").unwrap().0.len(), 0);
        assert!(choices("ram,gpu", "full").is_none());
        assert!(choices("ram", "big").is_none());
    }

    #[test]
    fn the_choices_land_in_the_settings_and_keep_the_rest() {
        let metrics = [String::from("dsk")];
        let text = applied(TEMPLATE, &metrics, "compact").unwrap();
        let cfg = crate::config::Config::parse(Some(&text));
        assert!(cfg.sys_enabled && cfg.ctx_compact);
        assert_eq!(cfg.metrics, [crate::config::Metric::Io]);
        assert_eq!(cfg.width, 16);
        let off = applied(&text, &[], "full").unwrap();
        let cfg = crate::config::Config::parse(Some(&off));
        assert!(!cfg.sys_enabled && !cfg.ctx_compact);
    }
}
