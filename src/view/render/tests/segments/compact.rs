use crate::config::Config;
use crate::plain;
use crate::render::text::tokens_tenth;
use crate::render::{render, Ctx, Data, Terminal};

fn bar(config: &str) -> String {
    let cfg = Config::parse(Some(config));
    let data = Data {
        ctx: Ctx {
            size: Some(200_000.0),
            pct: Some(30.0),
            tokens: Some(61_240),
        },
        window: None,
        quotas: None,
        spend: None,
        cache_warm: None,
        model: String::from("Opus 4"),
        effort: None,
        sys: Vec::new(),
        updating: false,
    };
    plain::strip(&render(
        &cfg,
        &cfg.colors(false),
        &data,
        0.0,
        &Terminal::WIDE,
    ))
}

#[test]
fn the_compact_context_shows_only_the_counts_with_one_decimal() {
    let text = bar("{\"ctx_style\": \"compact\"}");
    assert!(text.starts_with("61.2k/200k"), "{}", text);
    assert!(!text.contains("ctx"), "{}", text);
}

#[test]
fn the_full_context_keeps_its_label_and_whole_counts() {
    let text = bar("{\"ctx_style\": \"full\"}");
    assert!(text.contains("ctx"), "{}", text);
    assert!(text.contains("61k/200k"), "{}", text);
}

#[test]
fn tenths_move_to_the_next_unit_and_drop_a_zero_decimal() {
    assert_eq!(tokens_tenth(999), "999");
    assert_eq!(tokens_tenth(1_250), "1.3k");
    assert_eq!(tokens_tenth(200_000), "200k");
    assert_eq!(tokens_tenth(999_960), "1M");
    assert_eq!(tokens_tenth(1_049_000), "1M");
    assert_eq!(tokens_tenth(1_060_000), "1.1M");
}
