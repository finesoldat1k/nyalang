#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    /// Удобно склеивать спаны для составных выражений (например, lhs + rhs)
    pub fn merge(self, other: Span) -> Span {
        Span {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }

    /// Удобно доставать текст токена или числа: token.span.slice(text)
    pub fn slice<'a>(self, source: &'a str) -> &'a str {
        &source[self.start..self.end]
    }
}