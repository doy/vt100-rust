use std::ops::RangeInclusive;

mod helpers;

#[test]
fn scroll_regions() {
    helpers::fixture("decstbm");
}

#[test]
fn origin_mode() {
    helpers::fixture("origin_mode");
}

#[test]
fn decstbm_homes_the_cursor() {
    let mut parser = helpers::new(6, 10, 0);
    parser.process(b"1\r\n2\r\n3\r\n4\r\n5\r\n6\x1b[5;7H");
    parser.process(b"\x1b[2;4r");
    assert_eq!(parser.screen().cursor_position(), (0, 0));

    // the region is in effect: a line feed on its last row scrolls only it
    parser.process(b"\x1b[4;1H\n");
    assert_eq!(parser.screen().contents(), "1\n3\n4\n\n5\n6");
    assert_eq!(parser.screen().cursor_position(), (3, 0));
}

#[test]
fn decstbm_homes_the_cursor_in_origin_mode() {
    let mut parser = helpers::new(6, 10, 0);
    parser.process(b"\x1b[?6h\x1b[5;7H");
    parser.process(b"\x1b[2;4r");
    assert_eq!(parser.screen().cursor_position(), (1, 0));

    // the new region replaces the old one before the cursor is homed
    parser.process(b"\x1b[3;7H\x1b[4;6r");
    assert_eq!(parser.screen().cursor_position(), (3, 0));
}

#[test]
fn decstbm_ignores_an_invalid_region() {
    let mut parser = helpers::new(6, 10, 0);
    parser.process(b"1\r\n2\r\n3\r\n4\r\n5\r\n6");
    parser.process(b"\x1b[2;4r\x1b[3;6H");
    assert_eq!(parser.screen().cursor_position(), (2, 5));

    for invalid in [&b"\x1b[4;4r"[..], b"\x1b[5;2r", b"\x1b[7;9r"] {
        parser.process(invalid);
        assert_eq!(parser.screen().cursor_position(), (2, 5));
    }

    // the previous region is still in effect
    parser.process(b"\x1b[4;1H\n");
    assert_eq!(parser.screen().contents(), "1\n3\n4\n\n5\n6");

    // also in origin mode, where the cursor is relative to the region
    parser.process(b"\x1b[?6h\x1b[2;3H");
    assert_eq!(parser.screen().cursor_position(), (2, 2));
    parser.process(b"\x1b[3;3r");
    assert_eq!(parser.screen().cursor_position(), (2, 2));
}

#[test]
fn scrollback() {
    let mut parser = helpers::new(24, 80, 10);

    assert_eq!(parser.screen().scrollback_len(), 0);
    assert_eq!(parser.screen().scrollback_capacity(), 10);

    parser.process(b"1\r\n2\r\n3\r\n4\r\n5\r\n6\r\n7\r\n8\r\n9\r\n10\r\n11\r\n12\r\n13\r\n14\r\n15\r\n16\r\n17\r\n18\r\n19\r\n20\r\n21\r\n22\r\n23\r\n24");
    assert_eq!(
        parser.screen().contents(),
        "1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24"
    );

    parser.process(b"\r\n25\r\n26\r\n27\r\n28\r\n29\r\n30");
    assert_eq!(
        parser.screen().contents(),
        "7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24\n25\n26\n27\n28\n29\n30"
    );

    parser.screen_mut().set_scrollback(0);
    assert_eq!(parser.screen().scrollback(), 0);
    assert_eq!(
        parser.screen().contents(),
        "7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24\n25\n26\n27\n28\n29\n30"
    );

    parser.screen_mut().set_scrollback(1);
    assert_eq!(parser.screen().scrollback(), 1);
    assert_eq!(
        parser.screen().contents(),
        "6\n7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24\n25\n26\n27\n28\n29"
    );

    parser.screen_mut().set_scrollback(3);
    assert_eq!(parser.screen().scrollback(), 3);
    assert_eq!(
        parser.screen().contents(),
        "4\n5\n6\n7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24\n25\n26\n27"
    );

    parser.screen_mut().set_scrollback(6);
    assert_eq!(parser.screen().scrollback(), 6);
    assert_eq!(
        parser.screen().contents(),
        "1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24"
    );

    parser.screen_mut().set_scrollback(7);
    assert_eq!(parser.screen().scrollback(), 6);
    assert_eq!(
        parser.screen().contents(),
        "1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24"
    );

    parser.screen_mut().set_scrollback(0);
    assert_eq!(parser.screen().scrollback(), 0);
    assert_eq!(
        parser.screen().contents(),
        "7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24\n25\n26\n27\n28\n29\n30"
    );

    parser.screen_mut().set_scrollback(7);
    assert_eq!(parser.screen().scrollback(), 6);
    assert_eq!(
        parser.screen().contents(),
        "1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24"
    );

    parser.process(b"\r\n31");
    assert_eq!(parser.screen().scrollback(), 7);
    assert_eq!(
        parser.screen().contents(),
        "1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24"
    );

    parser.process(b"\r\n32");
    assert_eq!(parser.screen().scrollback(), 8);
    assert_eq!(
        parser.screen().contents(),
        "1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24"
    );

    parser.process(b"\r\n33");
    assert_eq!(parser.screen().scrollback(), 9);
    assert_eq!(
        parser.screen().contents(),
        "1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24"
    );

    parser.process(b"\r\n34");
    assert_eq!(parser.screen().scrollback(), 10);
    assert_eq!(
        parser.screen().contents(),
        "1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24"
    );

    parser.process(b"\r\n35");
    assert_eq!(parser.screen().scrollback(), 10);
    assert_eq!(
        parser.screen().contents(),
        "2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24\n25"
    );

    parser.process(b"\r\n36");
    assert_eq!(parser.screen().scrollback(), 10);
    assert_eq!(
        parser.screen().contents(),
        "3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24\n25\n26"
    );

    parser.screen_mut().set_scrollback(12);
    assert_eq!(parser.screen().scrollback(), 10);
    assert_eq!(
        parser.screen().contents(),
        "3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24\n25\n26"
    );

    parser.screen_mut().set_scrollback(0);
    assert_eq!(parser.screen().scrollback(), 0);
    assert_eq!(
        parser.screen().contents(),
        "13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24\n25\n26\n27\n28\n29\n30\n31\n32\n33\n34\n35\n36"
    );

    parser.process(b"\r\n37\r\n38");
    assert_eq!(parser.screen().scrollback(), 0);
    assert_eq!(
        parser.screen().contents(),
        "15\n16\n17\n18\n19\n20\n21\n22\n23\n24\n25\n26\n27\n28\n29\n30\n31\n32\n33\n34\n35\n36\n37\n38"
    );

    parser.screen_mut().set_scrollback(5);
    assert_eq!(parser.screen().scrollback(), 5);
    assert_eq!(
        parser.screen().contents(),
        "10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24\n25\n26\n27\n28\n29\n30\n31\n32\n33"
    );

    parser.process(b"\r\n39\r\n40");
    assert_eq!(parser.screen().scrollback(), 7);
    assert_eq!(
        parser.screen().contents(),
        "10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24\n25\n26\n27\n28\n29\n30\n31\n32\n33"
    );
}

#[test]
fn edge_of_screen() {
    let mut parser = vt100::Parser::default();
    let screen = parser.screen().clone();

    parser.process(b"\x1b[31m\x1b[24;75Hfooba\x08r\x08\x1b[1@a");
    assert_eq!(parser.screen().cursor_position(), (23, 79));
    assert_eq!(
        parser.screen().contents(),
        "\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n                                                                          foobar"
    );
    assert_eq!(
        parser.screen().contents_formatted(),
        "\x1b[?25h\x1b[m\x1b[H\x1b[J\x1b[24;75H\x1b[31mfoobar\x1b[24;80H"
    );
    assert_eq!(
        parser.screen().contents_diff(&screen),
        "\x1b[24;75H\x1b[31mfoobar\x1b[24;80H"
    );
}

#[test]
fn one_row_wrap_does_not_panic() {
    let mut parser = helpers::new(1, 1, 10);

    parser.process(b"ab");

    assert_eq!(parser.screen().contents(), "b");
}

#[test]
fn scrollback_larger_than_rows() {
    let mut parser = helpers::new(3, 20, 10);

    parser.process(gen_nums(1..=10, "\r\n").as_bytes());

    // 1. Extra rows returned
    parser.screen_mut().set_scrollback(4);
    assert_eq!(parser.screen().contents(), gen_nums(4..=6, "\n"));

    // 2. Subtraction overflow
    parser.screen_mut().set_scrollback(10);
    assert_eq!(parser.screen().contents(), gen_nums(1..=3, "\n"));
}

#[test]
fn clear_scrollback() {
    let mut parser = helpers::new(3, 20, 10);

    parser.process(gen_nums(1..=6, "\r\n").as_bytes());
    parser.screen_mut().set_scrollback(3);
    assert_eq!(parser.screen().scrollback(), 3);
    assert_eq!(parser.screen().contents(), gen_nums(1..=3, "\n"));

    parser.screen_mut().clear_scrollback();
    assert_eq!(parser.screen().scrollback(), 0);
    assert_eq!(parser.screen().contents(), gen_nums(4..=6, "\n"));

    parser.screen_mut().set_scrollback(10);
    assert_eq!(parser.screen().scrollback(), 0);
}

#[test]
fn erase_saved_lines_csi_3j() {
    let mut parser = helpers::new(3, 20, 10);

    parser.process(gen_nums(1..=6, "\r\n").as_bytes());
    assert_eq!(parser.screen().contents(), gen_nums(4..=6, "\n"));

    parser.screen_mut().set_scrollback(2);
    assert_eq!(parser.screen().scrollback(), 2);
    parser.process(b"\x1b[3J");

    assert_eq!(parser.screen().scrollback(), 0);
    assert_eq!(parser.screen().contents(), gen_nums(4..=6, "\n"));
    parser.screen_mut().set_scrollback(10);
    assert_eq!(parser.screen().scrollback(), 0);
}

#[test]
fn erase_saved_lines_csi_3j_preserves_modes() {
    let mut parser = helpers::new(3, 20, 10);

    parser.process(b"\x1b[?1h\x1b[?25l\x1b[?1000h\x1b[?1006h\x1b[?2004h");
    parser.process(gen_nums(1..=6, "\r\n").as_bytes());

    parser.screen_mut().set_scrollback(2);
    parser.process(b"\x1b[3J");

    assert_eq!(parser.screen().scrollback(), 0);
    assert_eq!(parser.screen().contents(), gen_nums(4..=6, "\n"));
    assert!(parser.screen().application_cursor());
    assert!(parser.screen().hide_cursor());
    assert!(parser.screen().bracketed_paste());
    assert_eq!(
        parser.screen().mouse_protocol_mode(),
        vt100::MouseProtocolMode::PressRelease
    );
    assert_eq!(
        parser.screen().mouse_protocol_encoding(),
        vt100::MouseProtocolEncoding::Sgr
    );
}

#[test]
fn scrollback_in_top_aligned_region() {
    // Regression: inline TUIs (e.g. codex) insert finalized history into the scrollback using
    // `SetScrollRegion(1..viewport_top)` + `\r\n` within the region. When the region top is the
    // screen top (scroll_top == 0), scrolled-off rows must enter the scrollback — equivalent to
    // full-screen scrolling, and matching xterm. Upstream's `!scroll_region_active()` dropped
    // these rows unconditionally, so such TUIs never built any scrollback.
    let mut parser = helpers::new(6, 10, 100);
    parser.process(b"row1\r\nrow2\r\nrow3\r\nrow4\r\nrow5\r\nrow6");

    // Scroll region 1..4 (screen top to row 4), cursor to region bottom, write 3 lines with
    // newlines -> 3 rows should land in the scrollback.
    parser.process(b"\x1b[1;4r\x1b[4;1Hh1\r\nh2\r\nh3\r\n\x1b[r");

    parser.screen_mut().set_scrollback(100);
    assert_eq!(parser.screen().scrollback(), 3);
    let back = parser.screen().contents();
    assert!(back.contains("row1"));
    assert!(back.contains("row2"));
    assert!(back.contains("row3"));
}

/// `CSI 3 J` clears the scrollback buffer, leaving the visible screen alone.
#[test]
fn erase_scrollback() {
    let mut parser = helpers::new(3, 10, 10);
    parser.process(b"1\r\n2\r\n3\r\n4\r\n5\r\n6");
    parser.screen_mut().set_scrollback(3);
    assert_eq!(parser.screen().contents(), "1\n2\n3");

    parser.process(b"\x1b[3J");
    // The rows the offset pointed at are gone, so the screen scrolls back
    // down to the bottom and can't scroll up again.
    assert_eq!(parser.screen().scrollback(), 0);
    assert_eq!(parser.screen().contents(), "4\n5\n6");
    parser.screen_mut().set_scrollback(3);
    assert_eq!(parser.screen().scrollback(), 0);
    assert_eq!(parser.screen().contents(), "4\n5\n6");

    // Rows that scroll off afterwards still go into the scrollback.
    parser.process(b"\r\n7");
    parser.screen_mut().set_scrollback(1);
    assert_eq!(parser.screen().contents(), "4\n5\n6");
}

/// `CSI 3 J` also discards the rows that `Screen::set_size` would otherwise
/// pull back onto the screen.
#[test]
fn erase_scrollback_then_grow() {
    let mut parser = helpers::new(3, 10, 10);
    parser.process(b"1\r\n2\r\n3\r\n4\r\n5\r\n6\x1b[3J");
    helpers::set_size(parser.screen_mut(), 6, 10);
    assert_eq!(parser.screen().contents(), "4\n5\n6");
    assert_eq!(parser.screen().cursor_position(), (2, 1));
}

/// `CSI 3 J` on the alternate screen does nothing, since it has no
/// scrollback.
#[test]
fn erase_scrollback_on_the_alternate_screen() {
    let mut parser = helpers::new(3, 10, 10);
    parser.process(b"1\r\n2\r\n3\r\n4\r\n5\r\n6");
    parser.process(b"\x1b[?1049h\x1b[3J\x1b[?1049l");
    parser.screen_mut().set_scrollback(3);
    assert_eq!(parser.screen().contents(), "1\n2\n3");
}

#[cfg(test)]
fn gen_nums(range: RangeInclusive<u8>, join: &str) -> String {
    range
        .map(|num| num.to_string())
        .collect::<Vec<String>>()
        .join(join)
}
