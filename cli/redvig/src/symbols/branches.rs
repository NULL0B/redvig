//! The branches of `#if` in C#. The parser reads the first one and skips the others as one piece, so their
//! names would be missing without a word. Where each branch is whole in itself, the lines between them
//! are hidden, and all are read as code. Where not, as in two heads for one body, the names of the skipped ones count.

use std::ops::Range;

/// What stands at a place of the text.
#[derive(PartialEq)]
enum Piece {
    /// `#else`, from the sign to the end of the line or to a comment.
    Directive,
    /// A string, a character, or a comment.
    Quoted,
    Code,
}

/// The end of a string that begins at `at`, where `quote` is its sign and may be tripled, or longer.
fn string_end(text: &[u8], at: usize, verbatim: bool) -> usize {
    let quote = text[at];
    let quotes = text[at..].iter().take_while(|b| **b == quote).count();
    if quote == b'"' && quotes >= 3 && !verbatim {
        let ends = text[at + quotes..].windows(quotes).position(|w| w.iter().all(|b| *b == quote));
        return ends.map_or(text.len(), |i| at + quotes + i + quotes);
    }
    let mut i = at + 1;
    while i < text.len() {
        match text[i] {
            b if b == quote && verbatim && text.get(i + 1) == Some(&quote) => i += 2,
            b if b == quote => return i + 1,
            b'\\' if !verbatim => i += 2,
            b'\n' if !verbatim => return i,
            _ => i += 1,
        }
    }
    text.len()
}

/// Calls `each` with the pieces of the text; white space is left out.
fn pieces(text: &[u8], mut each: impl FnMut(Piece, Range<usize>)) {
    let line_end = |at: usize| text[at..].iter().position(|b| *b == b'\n').map_or(text.len(), |i| at + i);
    let (mut at, mut first) = (0, true);
    while at < text.len() {
        let rest = &text[at..];
        let start = at;
        let piece = match rest[0] {
            b'\n' => {
                first = true;
                at += 1;
                continue;
            }
            b if b.is_ascii_whitespace() => {
                at += 1;
                continue;
            }
            b'#' if first => {
                let end = line_end(at);
                at = text[at..end].windows(2).position(|w| w == b"//").map_or(end, |i| at + i);
                Piece::Directive
            }
            b'/' if rest.starts_with(b"//") => {
                at = line_end(at);
                Piece::Quoted
            }
            b'/' if rest.starts_with(b"/*") => {
                at = rest[2..].windows(2).position(|w| w == b"*/").map_or(text.len(), |i| at + i + 4);
                Piece::Quoted
            }
            b'"' | b'\'' => {
                let verbatim = rest[0] == b'"' && (text[..at].ends_with(b"@") || text[..at].ends_with(b"@$"));
                at = string_end(text, at, verbatim);
                Piece::Quoted
            }
            _ => {
                at += 1;
                Piece::Code
            }
        };
        first = false;
        each(piece, start..at.min(text.len()));
    }
}

/// The word after the `#`.
fn directive(line: &[u8]) -> &[u8] {
    let word = line[1..].trim_ascii_start();
    &word[..word.iter().take_while(|b| b.is_ascii_alphabetic()).count()]
}

/// One `#if` that is still open.
struct Open {
    others: Vec<Range<usize>>,
    whole: bool,
    /// Of the current branch: open brackets, and its first and last sign.
    depth: i32,
    first: u8,
    last: u8,
    /// It begins with `namespace`. A file has only one `namespace A;`.
    namespace: bool,
    /// The open brackets at the end of the first branch.
    leaves: Option<i32>,
}

impl Open {
    fn end_branch(&mut self) {
        let ends = matches!(self.last, 0 | b';' | b'}' | b',') || (self.first == b'[' && self.last == b']');
        self.whole &= self.depth == 0 && ends && !(self.namespace && self.last == b';');
        self.leaves.get_or_insert(self.depth);
        (self.depth, self.first, self.last, self.namespace) = (0, 0, 0, false);
    }
}

/// The lines `#elif` and `#else` between branches that can all be read one after the other.
pub fn between(text: &[u8]) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut open: Vec<Open> = Vec::new();
    if !text.windows(3).any(|w| w == b"#el" || w == b"# e") {
        return out;
    }
    pieces(text, |piece, range| match piece {
        Piece::Directive => match directive(&text[range.clone()]) {
            b"if" => open.push(Open { others: vec![], whole: true, depth: 0, first: 0, last: 0, namespace: false, leaves: None }),
            b"else" | b"elif" => {
                if let Some(o) = open.last_mut() {
                    o.end_branch();
                    o.others.push(range);
                }
            }
            b"endif" => {
                let Some(mut o) = open.pop() else { return };
                let (last, namespace) = (o.last, o.namespace);
                o.end_branch();
                if let Some(around) = open.last_mut() {
                    around.depth += o.leaves.unwrap_or(0);
                    around.namespace |= namespace;
                    around.last = if last == 0 { around.last } else { last };
                    around.first = if around.first == 0 { last } else { around.first };
                }
                if o.whole {
                    out.extend(o.others);
                }
            }
            _ => {}
        },
        Piece::Quoted => {
            if !text[range.clone()].starts_with(b"/")
                && let Some(o) = open.last_mut()
            {
                (o.first, o.last) = (if o.first == 0 { b'"' } else { o.first }, b'"');
            }
        }
        Piece::Code => {
            let Some(o) = open.last_mut() else { return };
            let b = text[range.start];
            o.namespace |= o.first == 0 && text[range.start..].starts_with(b"namespace");
            match b {
                b'(' | b'[' | b'{' => o.depth += 1,
                b')' | b']' | b'}' => {
                    o.depth -= 1;
                    o.whole &= o.depth >= 0;
                }
                _ => {}
            }
            (o.first, o.last) = (if o.first == 0 { b } else { o.first }, b);
        }
    });
    out.sort_by_key(|r| r.start);
    out
}

/// Words that are never a name without an `@`, and `var`.
const RESERVED: &str = " abstract as base bool break byte case catch char checked class const continue decimal default delegate do double else enum event explicit extern false finally fixed float for foreach goto if implicit in int interface internal is lock long namespace new null object operator out override params private protected public readonly ref return sbyte sealed short sizeof stackalloc static string struct switch this throw true try typeof uint ulong unchecked unsafe ushort using var virtual void volatile while ";

/// The names in code that the parser skipped or did not understand, without strings, comments, and the words after a `#`.
pub fn words(text: &[u8]) -> Vec<Range<usize>> {
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b >= 0x80;
    let reserved = |w: &[u8]| std::str::from_utf8(w).is_ok_and(|w| RESERVED.contains(&format!(" {w} ")));
    let mut out: Vec<Range<usize>> = Vec::new();
    let mut add = |range: Range<usize>| match out.last_mut() {
        Some(last) if last.end == range.start => last.end = range.end,
        _ => out.push(range),
    };
    pieces(text, |piece, range| match piece {
        Piece::Code if word(text[range.start]) => add(range),
        // The condition of an `#elif`.
        Piece::Directive => {
            let line = &text[range.clone()];
            let name = directive(line);
            if matches!(name, b"if" | b"elif") {
                let from = line.len() - line[1..].trim_ascii_start().len() + name.len();
                (from..line.len()).filter(|i| word(line[*i])).for_each(|i| add(range.start + i..range.start + i + 1));
            }
        }
        _ => {}
    });
    out.retain(|r| !text[r.start].is_ascii_digit() && !reserved(&text[r.clone()]));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<&str> {
        between(text.as_bytes()).into_iter().map(|r| text[r].trim_end()).collect()
    }

    #[test]
    fn whole_branches_are_joined() {
        assert_eq!(lines("#if A\nint a;\n#elif B // or\nvoid F() { g(\"}\"); }\n#else\n#endif\n"), ["#elif B", "#else"]);
        assert_eq!(lines("#if A\n[Old]\n#else\n[New(1)]\n#endif\nint a;"), ["#else"]);
        assert_eq!(lines("enum E {\n#if A\nX,\n#else\nY, Z,\n#endif\n}"), ["#else"]);
        // Two heads for one body, a part of an expression, and a bracket that only one closes.
        for text in ["#if A\nvoid F()\n#else\nvoid G()\n#endif\n{ }", "x = \n#if A\n1 +\n#else\n2 +\n#endif\n3;", "#if A\nif (a) {\n#else\nif (b) {\n#endif\n}"] {
            assert_eq!(lines(text), [""; 0], "{text}");
        }
        assert_eq!(lines("#if A\n#if B\nnamespace A;\n#elif C\nnamespace B;\n#endif\n#else\nnamespace C;\n#endif"), [""; 0]);
        assert_eq!(lines("#if A\nnamespace A { }\n#else\nnamespace B { }\n#endif"), ["#else"]);
        // The inner one alone.
        assert_eq!(lines("#if A\nvoid F()\n#else\nvoid G(\n#if B\nint a,\n# else\nint b,\n#endif\nint c)\n#endif\n{ }"), ["# else"]);
        assert_eq!(lines("var a = @\"\n#if\n\\\"; \n#if A\nb();\n#else\nc('\"');\n#endif\n#else\n#endif"), ["#else"]);
        assert_eq!(lines("#else\n#endif\n#if"), [""; 0]);
    }

    #[test]
    fn words_of_a_branch() {
        let text = "#elif NET && X1 // no\npublic Shop F(int a1) // no\n#if B\n{ \"no\" + 'n' + 10 + \"\"\" \" no \"\"\"; }\n#endif";
        let found: Vec<&str> = words(text.as_bytes()).into_iter().map(|r| &text[r]).collect();
        assert_eq!(found, ["NET", "X1", "Shop", "F", "a1", "B"]);
    }
}
