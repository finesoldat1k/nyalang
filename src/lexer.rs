use crate::span::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Int,
    Float,
    String,
    Char,

    Plus,
    Minus,
    Star,
    Slash,
    
    Eof,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LexErrorKind {
    UnexpectedChar(char),
    UnterminatedString,
    UnterminatedChar,
    InvalidEscape(char),
    InvalidCharLength,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LexError {
    pub kind: LexErrorKind,
    pub span: Span,
}

pub fn lex(text: &str) -> Result<Vec<Token>, LexError> {
    let mut tokens = Vec::new();
    let mut symbols = text.char_indices().peekable();

    while let Some((offset, symbol)) = symbols.next() {
        match symbol {
            c if c.is_ascii_whitespace() => continue,
            '+' => tokens.push(Token {
                kind: TokenKind::Plus,
                span: Span {
                    start: offset,
                    end: offset + symbol.len_utf8(),
                },
            }),
            '-' => tokens.push(Token {
                kind: TokenKind::Minus,
                span: Span {
                    start: offset,
                    end: offset + symbol.len_utf8(),
                },
            }),
            '*' => tokens.push(Token {
                kind: TokenKind::Star,
                span: Span {
                    start: offset,
                    end: offset + symbol.len_utf8(),
                },
            }),
            '/' => {
                match symbols.peek() {
                    Some((_, '/')) => {
                        symbols.next();
                        while let Some((_, next_symbol)) = symbols.peek()
                            && *next_symbol != '\r'
                            && *next_symbol != '\n'
                        {
                            symbols.next();
                        }
                    },
                    _ => tokens.push(Token {
                        kind: TokenKind::Slash,
                        span: Span {
                            start: offset,
                            end: offset + symbol.len_utf8(),
                        },
                    }),
                }
            },
            c if c.is_ascii_digit() => {
                let start = offset;
                let mut end = offset + symbol.len_utf8();

                while let Some(&(next_offset, next_symbol)) = symbols.peek() {
                    if !next_symbol.is_ascii_digit() {
                        break;
                    }

                    end = next_offset + next_symbol.len_utf8();
                    symbols.next();
                }

                if let Some((next_offset, next_symbol)) = symbols.peek().copied() && next_symbol == '.' {
                    symbols.next();
                    match symbols.peek() {
                        Some((_, next_int_symbol)) if next_int_symbol.is_ascii_digit() => {
                            while let Some(&(next_offset, next_int_symbol)) = symbols.peek() {
                                if !next_int_symbol.is_ascii_digit() {
                                    break;
                                }

                                end = next_offset + next_int_symbol.len_utf8();
                                symbols.next();
                            }

                            tokens.push(Token {
                                kind: TokenKind::Float,
                                span: Span {
                                    start,
                                    end,
                                },
                            });
                        }
                        _ => return Err(LexError {
                            kind: LexErrorKind::UnexpectedChar('.'),
                            span: Span {
                                start: next_offset,
                                end: next_offset + next_symbol.len_utf8(),
                            },
                        })
                    }
                    
                } else {
                    tokens.push(Token {
                        kind: TokenKind::Int,
                        span: Span {
                            start,
                            end,
                        },
                    });
                }
            },
            '"' => {
                let mut closing_end: Option<usize> = None;
                while let Some((next_offset, next_symbol)) = symbols.next()
                {
                    match next_symbol {
                        '"' => {
                            closing_end = Some(next_offset + next_symbol.len_utf8());
                            break;
                        },
                        '\r' => return Err(LexError {
                            kind: LexErrorKind::UnterminatedString,
                            span: Span {
                                start: offset,
                                end: next_offset + next_symbol.len_utf8(),
                            }
                        }),
                        '\n' => return Err(LexError {
                            kind: LexErrorKind::UnterminatedString,
                            span: Span {
                                start: offset,
                                end: next_offset + next_symbol.len_utf8(),
                            }
                        }),
                        '\\' => {
                            let Some((esc_offset, esc_char)) = symbols.next() else {
                                return Err(LexError {
                                    kind: LexErrorKind::UnterminatedString,
                                    span: Span { start: offset, end: text.len() },
                                });
                            };
                            match esc_char {
                                '"' | '\\' | 'n' | 'r' | 't' => {}
                                other => {
                                    return Err(LexError {
                                        kind: LexErrorKind::InvalidEscape(other),
                                        span: Span {
                                            start: esc_offset,
                                            end: esc_offset + other.len_utf8(),
                                        },
                                    });
                                }
                            }
                        }
                        _ => {},
                    }
                }
                
                match closing_end {
                    Some(end) => tokens.push(Token {
                        kind: TokenKind::String,
                        span: Span {
                            start: offset,
                            end,
                        }
                    }),
                    None => return Err(LexError {
                        kind: LexErrorKind::UnterminatedString,
                        span: Span {
                            start: offset,
                            end: text.len(),
                        }
                    }),
                }
            },
            '\'' => {
                let mut closing_end: Option<usize> = None;
                let mut char_len: usize = 0;
                while let Some((next_offset, next_symbol)) = symbols.next()
                {
                    match next_symbol {
                        '\'' => {
                            closing_end = Some(next_offset + next_symbol.len_utf8());
                            break;
                        },
                        '\r' => return Err(LexError {
                            kind: LexErrorKind::UnterminatedChar,
                            span: Span {
                                start: offset,
                                end: next_offset,
                            }
                        }),
                        '\n' => return Err(LexError {
                            kind: LexErrorKind::UnterminatedChar,
                            span: Span {
                                start: offset,
                                end: next_offset,
                            }
                        }),
                        '\\' => {
                            let Some((esc_offset, esc_char)) = symbols.next() else {
                                return Err(LexError {
                                    kind: LexErrorKind::UnterminatedChar,
                                    span: Span { start: offset, end: text.len() },
                                });
                            };
                            match esc_char {
                                '\'' | '\\' | 'n' | 'r' | 't' => char_len += 1,
                                other => {
                                    return Err(LexError {
                                        kind: LexErrorKind::InvalidEscape(other),
                                        span: Span {
                                            start: esc_offset,
                                            end: esc_offset + other.len_utf8(),
                                        },
                                    });
                                }
                            }
                        }
                        _ => char_len += 1,
                    }
                }
                
                match closing_end {
                    Some(end) => {
                        if char_len != 1 {
                            return Err(LexError {
                                kind: LexErrorKind::InvalidCharLength,
                                span: Span {
                                    start: offset,
                                    end,
                                }
                            });
                        }

                        tokens.push(Token {
                            kind: TokenKind::Char,
                            span: Span {
                                start: offset,
                                end,
                            }
                        });
                    },
                    None => return Err(LexError {
                        kind: LexErrorKind::UnterminatedChar,
                        span: Span {
                            start: offset,
                            end: text.len(),
                        }
                    }),
                }
            }
            found => {
                return Err(LexError {
                    kind: LexErrorKind::UnexpectedChar(found),
                    span: Span {
                        start: offset,
                        end: offset + found.len_utf8(),
                    },
                });
            },
        }
    }

    tokens.push(Token {
        kind: TokenKind::Eof,
        span: Span {
            start: text.len(),
            end: text.len(),
        },
    });

    Ok(tokens)
}
