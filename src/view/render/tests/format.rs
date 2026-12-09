use crate::render::text::{pct_text, reset_text, tokens};

#[test]
fn labels_shorten_and_cells_stay_within_the_bar() {
    assert_eq!(tokens(2500), "3k");
    assert_eq!(tokens(3500), "4k");
    assert_eq!(tokens(999), "999");
    assert_eq!(reset_text(59.9, false), "0m");
    assert_eq!(reset_text(5000.0, false), "1h23m");
    assert_eq!(reset_text(200000.0, true), "2d07h");
    assert_eq!(reset_text(-5.0, true), "0m");
}

#[test]
fn huge_values_are_clamped() {
    assert_eq!(tokens(u64::MAX), "999B");
    assert_eq!(reset_text(1e300, true), "99d00h");
    assert_eq!(reset_text(f64::INFINITY, false), "2376h00m");
    assert_eq!(reset_text(f64::NAN, true), "0m");
}

#[test]
fn a_count_close_to_a_million_moves_to_the_next_unit() {
    assert_eq!(tokens(999_499), "999k");
    assert_eq!(tokens(999_500), "1M");
    assert_eq!(tokens(999_999), "1M");
    assert_eq!(tokens(999_499_999), "999M");
    assert_eq!(tokens(999_500_000), "1B");
    assert_eq!(tokens(1_499), "1k");
    assert_eq!(tokens(1_500), "2k");
    assert_eq!(tokens(2_500), "3k");
}

#[test]
fn negative_percent_reads_zero() {
    assert_eq!(pct_text(Some(-3.0)), "0%");
}

#[test]
fn non_finite_percent_reads_dashes() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(pct_text(Some(value)), "--%");
    }
}

#[test]
fn huge_percent_is_clamped() {
    assert_eq!(pct_text(Some(1e300)), "1000%");
}

#[test]
fn negative_zero_percent_reads_zero() {
    assert_eq!(pct_text(Some(-0.0)), "0%");
}

#[test]
fn system_percent_is_a_whole_number() {
    assert_eq!(pct_text(Some(24.0)), "24%");
    assert_eq!(pct_text(Some(25.3)), "25%");
    assert_eq!(pct_text(Some(12.5)), "13%");
    assert_eq!(pct_text(None), "--%");
}

#[test]
fn memory_under_a_gigabyte_reads_in_megabytes() {
    use crate::render::line::{memory, used_memory, GIB};
    assert_eq!(memory(512.0 * 1_048_576.0), "512M");
    assert_eq!(memory(GIB), "1G");
    assert_eq!(memory(2.26 * GIB), "2.3G");
    assert_eq!(used_memory(512.0 * 1_048_576.0, 8.0 * GIB), "512M");
    assert_eq!(used_memory(2.26 * GIB, 8.0 * GIB), "2.3");
}

#[test]
fn a_zero_decimal_is_dropped() {
    use crate::render::text::decimal;
    assert_eq!(decimal(16.0), "16");
    assert_eq!(decimal(15.96), "16");
    assert_eq!(decimal(1.74), "1.7");
}
