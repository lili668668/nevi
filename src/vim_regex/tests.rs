use std::borrow::Cow;
use std::time::{Duration, Instant};

use super::*;

struct Lines(Vec<String>);

impl SearchText for Lines {
    fn line_count(&self) -> usize {
        self.0.len()
    }

    fn line(&self, index: usize) -> Cow<'_, str> {
        Cow::Borrowed(&self.0[index])
    }
}

fn lines(text: &str) -> Lines {
    Lines(text.split('\n').map(str::to_string).collect())
}

fn compile(source: &str) -> Pattern {
    Pattern::compile(source, Case::default(), Some("sub"))
        .unwrap_or_else(|error| panic!("{source}: {error}"))
}

fn spans(source: &str, text: &str) -> Vec<((usize, usize), (usize, usize))> {
    let pattern = compile(source);
    let text = lines(text);
    let context = MatchContext {
        cursor: (0, 2),
        cursor_line: text.0[0].clone(),
        tab_width: 4,
        ..MatchContext::default()
    };
    let mut matcher = Matcher::new(&pattern, &text, &context, Duration::from_secs(5));
    let mut found = Vec::new();
    matcher
        .matches_in(0..text.0.len(), |_, span| {
            found.push((span.start, span.end));
            true
        })
        .unwrap_or_else(|error| panic!("{source}: {error}"));
    found
}

fn matched(source: &str, text: &str) -> Vec<String> {
    let owned = lines(text);
    spans(source, text)
        .into_iter()
        .map(|(start, end)| {
            if start.0 == end.0 {
                return owned.0[start.0][start.1..end.1].to_string();
            }
            let mut piece = owned.0[start.0][start.1..].to_string();
            for line in start.0 + 1..end.0 {
                piece.push('\n');
                piece.push_str(&owned.0[line]);
            }
            piece.push('\n');
            if let Some(line) = owned.0.get(end.0) {
                piece.push_str(&line[..end.1]);
            }
            piece
        })
        .collect()
}

#[test]
fn magic_levels_change_what_is_special() {
    assert_eq!(matched("a.c", "abc a.c"), ["abc", "a.c"]);
    assert_eq!(matched("\\Va.c", "abc a.c"), ["a.c"]);
    assert_eq!(matched("\\Ma.c", "abc a.c"), ["a.c"]);
    assert_eq!(matched("\\Ma\\.c", "abc a.c"), ["abc", "a.c"]);
    assert_eq!(matched("\\va(b|x)+c", "abbc axc"), ["abbc", "axc"]);
    assert_eq!(matched("a\\V.c", "abc a.c"), ["a.c"]);
    assert_eq!(matched("x*", "*x*"), ["", "x", ""]);
    assert_eq!(spans("$", "ab"), [((0, 2), (0, 2))]);
    assert_eq!(matched("^*a", "*a"), ["*a"]);
}

#[test]
fn anchors_are_special_only_at_the_ends_of_a_branch() {
    assert_eq!(matched("a^b", "a^b"), ["a^b"]);
    assert_eq!(matched("a$b", "a$b"), ["a$b"]);
    assert_eq!(matched("^ab\\|cd$", "ab cd"), ["ab", "cd"]);
    assert_eq!(matched("\\(^a\\)", "aa"), ["a"]);
    assert_eq!(matched("a\\$", "a$ a"), ["a$"]);
}

#[test]
fn counts_and_groups() {
    assert_eq!(matched("ba\\{2,3}", "baaaa ba"), ["baaa"]);
    assert_eq!(matched("ba\\{-2,3}", "baaaa"), ["baa"]);
    assert_eq!(matched("ba\\{3,1}", "baaaa"), ["baaa"]);
    assert_eq!(matched("ba\\=x", "bx bax baax"), ["bx", "bax"]);
    assert_eq!(matched("\\(o\\+\\)x\\1", "ooxoo oxa"), ["ooxoo"]);
    assert_eq!(matched("\\(q\\)\\=a\\1", "a qaq"), ["a", "qaq"]);
    assert_eq!(matched("\\%(ab\\)\\+", "ababab"), ["ababab"]);
    assert_eq!(
        matched("f\\%[oob]x", "fx fox foobx"),
        ["fx", "fox", "foobx"]
    );
    assert_eq!(matched("\\d\\+\\&12", "312 125"), ["12", "12"]);
}

#[test]
fn match_bounds_and_look_around() {
    assert_eq!(spans("foo\\zsbar", "foobar"), [((0, 3), (0, 6))]);
    assert_eq!(spans("foo\\zebar", "foobar"), [((0, 0), (0, 3))]);
    assert_eq!(matched("foo\\(bar\\)\\@=", "foobaz foobar"), ["foo"]);
    assert_eq!(
        spans("foo\\(bar\\)\\@!", "foobar foox"),
        [((0, 7), (0, 10))]
    );
    assert_eq!(
        spans("\\(foo\\)\\@<=bar", "xxxbar foobar"),
        [((0, 10), (0, 13))]
    );
    assert_eq!(spans("\\%(foo\\)\\@2<=bar", "foobar"), []);
    assert_eq!(matched("\\(a*\\)\\@>a", "aaa"), Vec::<String>::new());
}

#[test]
fn collections_and_classes() {
    assert_eq!(matched("[a-c\\]]\\+", "xab]cx"), ["ab]c"]);
    assert_eq!(matched("[^]a]\\+", "a]bc"), ["bc"]);
    assert_eq!(matched("[[:upper:]]\\+", "abÉCd"), ["ÉC"]);
    assert_eq!(matched("[abc", "x[abc"), ["[abc"]);
    assert_eq!(matched("\\d\\+", "a12b"), ["12"]);
    assert_eq!(matched("\\K\\+", "1ab2_é"), ["ab", "_é"]);
    assert_eq!(matched("\\f\\+", "a/b.c d:e"), ["a/b.c", "d", "e"]);
    assert_eq!(matched("[\\d97\\x2e]\\+", "xa.x"), ["a."]);
    assert_eq!(matched("\\%d97\\%x62\\%u20AC", "ab€"), ["ab€"]);
}

#[test]
fn word_boundaries_follow_the_keyword_definition() {
    assert_eq!(spans("\\<foo\\>", "foo_ xfoo foo"), [((0, 10), (0, 13))]);
    assert_eq!(spans("\\<f.o\\>", "foo_ xfoo fxo"), [((0, 10), (0, 13))]);
    for ch in ['a', '1', '_', 'é', '中', '²', ' ', '-'] {
        let text = format!("x{ch}");
        let by_class = !spans("\\kk\\@!", "k").is_empty()
            && spans("x\\k", &text) == [((0, 0), (0, text.len()))];
        assert_eq!(by_class, crate::editor::Editor::is_word_char(ch), "{ch}");
    }
}

#[test]
fn matches_can_span_lines() {
    assert_eq!(matched("one\\ntwo", "one\ntwo"), ["one\ntwo"]);
    assert_eq!(matched("e\\_s\\+t", "one\n  two"), ["e\n  t"]);
    assert_eq!(matched("^two$", "one\ntwo\n"), ["two"]);
    assert_eq!(spans("$", "ab\n"), [((0, 2), (0, 2)), ((1, 0), (1, 0))]);
    assert_eq!(spans("\\n", "a\n"), [((0, 1), (1, 0)), ((1, 0), (2, 0))]);
    assert_eq!(
        spans("\\%^\\|\\%$", "a\nb"),
        [((0, 0), (0, 0)), ((1, 1), (1, 1))]
    );
    assert_eq!(spans("a\\nb", "a\nx\na\nb"), [((2, 0), (3, 1))]);
}

#[test]
fn position_atoms() {
    let text = "abcd\nabcd";
    assert_eq!(spans("\\%2l.", text).first(), Some(&((1, 0), (1, 1))));
    assert_eq!(spans("\\%<2l.", text).len(), 4);
    assert_eq!(spans("\\%3c.", text), [((0, 2), (0, 3)), ((1, 2), (1, 3))]);
    assert_eq!(spans("\\%>3v.", text), [((0, 3), (0, 4)), ((1, 3), (1, 4))]);
    assert_eq!(
        spans("\\%<2cab", text),
        [((0, 0), (0, 2)), ((1, 0), (1, 2))]
    );
    assert_eq!(spans("\\%#.", text), [((0, 2), (0, 3))]);
}

#[test]
fn case_follows_the_options_and_the_atoms() {
    let smart = Case {
        ignore: true,
        smart: true,
    };
    let count = |source: &str, text: &str| {
        let pattern = Pattern::compile(source, smart, None).unwrap();
        let text = lines(text);
        let context = MatchContext::default();
        let mut matcher = Matcher::new(&pattern, &text, &context, Duration::from_secs(5));
        let mut count = 0;
        matcher
            .matches_in(0..1, |_, _| {
                count += 1;
                true
            })
            .unwrap();
        count
    };
    assert_eq!(count("abc", "abc ABC"), 2);
    assert_eq!(count("Abc", "abc Abc"), 1);
    assert_eq!(count("abc\\C", "abc ABC"), 1);
    assert_eq!(count("Abc\\c", "abc ABC"), 2);
    assert_eq!(count("\\Sbc", "abc ABC"), 2);
    assert_eq!(count("\\l", "aB"), 1);
    assert_eq!(count("[a-z]", "aB"), 2);
}

#[test]
fn invalid_patterns_report_vims_errors() {
    for (source, message) in [
        ("\\(a", "E54: Unmatched \\("),
        ("\\va(", "E54: Unmatched ("),
        ("a\\)", "E55: Unmatched \\)"),
        ("\\%(a", "E53: Unmatched \\%("),
        (
            "a**",
            "E871: (NFA regexp) Can't have a multi follow a multi",
        ),
        ("\\+", "E866: (NFA regexp) Misplaced +"),
        ("\\1", "E65: Illegal back reference"),
        (
            "a\\{2",
            "E870: (NFA regexp) Error reading repetition limits",
        ),
        ("\\%[abc", "E69: Missing ] after \\%["),
        ("\\%[]", "E70: Empty \\%[]"),
        ("\\z(a\\)", "E66: \\z( not allowed here"),
        ("[z-a]", "E944: Reverse range in character class"),
    ] {
        let error = Pattern::compile(source, Case::default(), None).unwrap_err();
        assert_eq!(error.to_string(), message, "{source}");
    }
}

#[test]
fn a_pattern_that_backtracks_too_much_gives_up() {
    let started = Instant::now();
    let pattern = compile("\\(a*\\)*\\1\\(a*\\)*\\2b");
    let text = Lines(vec!["a".repeat(5_000)]);
    let context = MatchContext::default();
    let mut matcher = Matcher::new(&pattern, &text, &context, Duration::from_secs(1));
    let error = matcher
        .matches_in(0..1, |_, _| true)
        .expect_err("the pattern never matches");
    assert!(error.to_string().starts_with("Pattern took too long"));
    assert!(started.elapsed() < Duration::from_secs(20));
}

#[test]
fn a_search_reads_a_large_text_only_a_few_times() {
    let many_lines = format!(
        "{}needle\nat end",
        "some ordinary text here\n".repeat(300_000)
    );
    let long_line = format!("{}at end", "ab ".repeat(300_000));
    for (source, text, matches) in [
        ("needle\\nat", &many_lines, 1),
        ("a[b]", &long_line, 300_000),
    ] {
        let pattern = compile(source);
        let text = lines(text);
        let context = MatchContext::default();
        let mut matcher = Matcher::new(&pattern, &text, &context, Duration::from_secs(10));
        let mut found = 0;
        matcher
            .matches_in(0..text.0.len(), |_, _| {
                found += 1;
                true
            })
            .unwrap_or_else(|error| panic!("{source}: {error}"));
        assert_eq!(found, matches, "{source}");
    }
}

#[test]
fn captures_give_the_groups() {
    let pattern = compile("\\(o\\+\\)\\(x\\)\\zsy");
    let text = lines("fooxy");
    let context = MatchContext::default();
    let mut matcher = Matcher::new(&pattern, &text, &context, Duration::from_secs(5));
    let found = matcher.match_from(0, 0).unwrap().expect("a match");
    let groups = matcher.captures(found).unwrap();
    assert_eq!(groups[0].as_deref(), Some("y"));
    assert_eq!(groups[1].as_deref(), Some("oo"));
    assert_eq!(groups[2].as_deref(), Some("x"));
}

#[test]
fn the_delimiter_ends_the_pattern_as_in_vim() {
    assert_eq!(
        split_at_delimiter("abc/e", '/'),
        ("abc".to_string(), Some("e"))
    );
    assert_eq!(
        split_at_delimiter("a\\/b", '/'),
        ("a\\/b".to_string(), None)
    );
    assert_eq!(
        split_at_delimiter("[/]/e", '/'),
        ("[/]".to_string(), Some("e"))
    );
    assert_eq!(split_at_delimiter("a[/e", '/'), ("a[/e".to_string(), None));
    assert_eq!(split_at_delimiter("x\\?", '?'), ("x?".to_string(), None));
    assert_eq!(
        split_at_delimiter("\\V[/]", '/'),
        ("\\V[".to_string(), Some("]"))
    );
}
