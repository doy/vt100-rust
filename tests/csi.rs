mod helpers;

#[test]
fn absolute_movement() {
    helpers::fixture("absolute_movement");
}

#[test]
fn horizontal_vertical_position() {
    let mut vt = helpers::new(5, 10, 0);

    vt.process(b"\x1b[3;7fX");
    assert_eq!(vt.screen().cell(2, 6).unwrap().contents(), "X");
    assert_eq!(vt.screen().cursor_position(), (2, 7));

    vt.process(b"\x1b[fY");
    assert_eq!(vt.screen().cell(0, 0).unwrap().contents(), "Y");
}

#[test]
fn row_clamp() {
    let mut vt = vt100::Parser::default();
    assert_eq!(vt.screen().cursor_position(), (0, 0));
    vt.process(b"\x1b[15d");
    assert_eq!(vt.screen().cursor_position(), (14, 0));
    vt.process(b"\x1b[150d");
    assert_eq!(vt.screen().cursor_position(), (23, 0));
}

#[test]
fn relative_movement() {
    helpers::fixture("relative_movement");
}

#[test]
fn ed() {
    helpers::fixture("ed");
}

#[test]
fn el() {
    helpers::fixture("el");
}

#[test]
fn ich_dch_ech() {
    helpers::fixture("ich_dch_ech");
}

#[test]
fn il_dl() {
    helpers::fixture("il_dl");
}

#[test]
fn scroll() {
    helpers::fixture("scroll");
}

#[test]
fn xtwinops() {
    struct Callbacks;
    impl vt100::Callbacks for Callbacks {
        fn resize(
            &mut self,
            screen: &mut vt100::Screen,
            (rows, cols): (u16, u16),
        ) {
            helpers::set_size(screen, rows, cols);
        }
    }

    let mut vt = helpers::new_with_callbacks(24, 80, 0, Callbacks);
    assert_eq!(helpers::size(vt.screen()), (24, 80));
    vt.process(b"\x1b[8;24;80t");
    assert_eq!(helpers::size(vt.screen()), (24, 80));
    vt.process(b"\x1b[8t");
    assert_eq!(helpers::size(vt.screen()), (24, 80));
    vt.process(b"\x1b[8;80;24t");
    assert_eq!(helpers::size(vt.screen()), (80, 24));
    vt.process(b"\x1b[8;24t");
    assert_eq!(helpers::size(vt.screen()), (24, 24));

    let mut vt = helpers::new_with_callbacks(24, 80, 0, Callbacks);
    assert_eq!(helpers::size(vt.screen()), (24, 80));
    vt.process(b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
    assert_eq!(
        vt.screen().rows(0, 80).next().unwrap(),
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    );
    assert_eq!(vt.screen().rows(0, 80).nth(1).unwrap(), "aaaaaaaaaa");
    vt.process(
        b"\x1b[H\x1b[8;24;15tbbbbbbbbbbbbbbbbbbbb\x1b[8;24;80tcccccccccccccccccccc",
    );
    assert_eq!(vt.screen().rows(0, 80).next().unwrap(), "bbbbbbbbbbbbbbb");
    assert_eq!(
        vt.screen().rows(0, 80).nth(1).unwrap(),
        "bbbbbcccccccccccccccccccc"
    );
}

#[test]
fn hpa() {
    let mut vt = vt100::Parser::default();

    // HPA (CSI `) is equivalent to CHA (CSI G) - Horizontal Position Absolute
    vt.process(b"hello");
    assert_eq!(vt.screen().cursor_position(), (0, 5));

    // Move to column 10 (1-indexed, so position 9)
    vt.process(b"\x1b[10`");
    assert_eq!(vt.screen().cursor_position(), (0, 9));

    // Move to column 1 (default)
    vt.process(b"\x1b[`");
    assert_eq!(vt.screen().cursor_position(), (0, 0));

    // Move to column 50
    vt.process(b"\x1b[50`");
    assert_eq!(vt.screen().cursor_position(), (0, 49));

    // Clamp to screen width (80 columns, so max position is 79)
    vt.process(b"\x1b[500`");
    assert_eq!(vt.screen().cursor_position(), (0, 79));
}

#[test]
fn rep() {
    let mut vt = vt100::Parser::default();

    // REP (CSI b) repeats the last printed character
    vt.process(b"x\x1b[5b");
    assert_eq!(vt.screen().rows(0, 80).next().unwrap(), "xxxxxx");
    assert_eq!(vt.screen().cursor_position(), (0, 6));

    // REP with default count of 1
    vt.process(b"\x1b[Hy\x1b[b");
    assert_eq!(vt.screen().rows(0, 80).next().unwrap(), "yyxxxx");
    assert_eq!(vt.screen().cursor_position(), (0, 2));

    // REP on a new line
    vt.process(b"\x1b[2;1Ha\x1b[3b");
    assert_eq!(vt.screen().rows(0, 80).nth(1).unwrap(), "aaaa");

    // REP should not do anything if no character was printed yet
    let mut vt2 = vt100::Parser::default();
    vt2.process(b"\x1b[5b");
    assert_eq!(vt2.screen().rows(0, 80).next().unwrap(), "");
    assert_eq!(vt2.screen().cursor_position(), (0, 0));
}

#[test]
fn scosc_scorc() {
    let mut vt = helpers::new(3, 20, 0);

    // CSI s and CSI u save and restore the cursor like ESC 7 and ESC 8
    vt.process(b"ab\x1b[scd\r\nef\x1b[uX");
    assert_eq!(vt.screen().rows(0, 20).next().unwrap(), "abXd");
    assert_eq!(vt.screen().cursor_position(), (0, 3));

    // the kitty keyboard protocol query, CSI ? u, is not a restore
    let mut vt = helpers::new(3, 20, 0);
    vt.process(b"ab\x1b[scd\x1b[?u");
    assert_eq!(vt.screen().cursor_position(), (0, 4));

    // the two forms share one saved position: CSI s then ESC 8, and
    // ESC 7 then CSI u
    let mut vt = helpers::new(3, 20, 0);
    vt.process(b"ab\x1b[scd\r\n\x1b8");
    assert_eq!(vt.screen().cursor_position(), (0, 2));
    vt.process(b"\x1b[2;5H\x1b7\x1b[1;1H\x1b[u");
    assert_eq!(vt.screen().cursor_position(), (1, 4));
}

#[test]
fn scosc_scorc_with_parameters_are_not_a_save_or_a_restore() {
    #[derive(Default)]
    struct Callbacks(Vec<String>);
    impl vt100::Callbacks for Callbacks {
        fn unhandled_csi(
            &mut self,
            _: &mut vt100::Screen,
            _: Option<u8>,
            _: Option<u8>,
            params: &[&[u16]],
            c: char,
        ) {
            self.0.push(format!("{params:?} {c}"));
        }
    }

    // CSI Pl ; Pr s (DECSLRM) and CSI 1 u do not save or restore; the
    // cursor stays where it was and the sequences are reported
    let mut vt = helpers::new_with_callbacks(3, 20, 0, Callbacks::default());
    vt.process(b"ab\x1b[1;10scd\x1b[1uX");
    assert_eq!(vt.screen().rows(0, 20).next().unwrap(), "abcdX");
    assert_eq!(vt.callbacks().0, ["[[1], [10]] s", "[[1]] u"]);

    // an explicit 0 is the same as none, as `vte` reports them alike (xterm
    // does not save or restore for a written 0)
    let mut vt = helpers::new(3, 20, 0);
    vt.process(b"ab\x1b[0scd\x1b[0uX");
    assert_eq!(vt.screen().rows(0, 20).next().unwrap(), "abXd");
}
