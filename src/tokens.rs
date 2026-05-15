#[derive(Debug, PartialEq)]
#[allow(dead_code)]
pub enum TokenKind {
    // keywords
    If,
    Else,
    While,
    Return,
    Int,
    Char,
    Void,

    // identificadores y literales
    Identifier,
    IntegerLiteral,
    FloatLiteral,
    StringLiteral,
    CharLiteral,

    // operadores
    Plus,
    Minus,
    Star,
    Slash,
    Equal,
    EqualEqual,
    BangEqual,

    // delimitadores
    LParen,
    RParen,
    LBrace,
    RBrace,
    Semicolon,
    Comma,
    LineComment,
    BeginMultiLineComment,
    EndMultiLineComment,

    EOF,
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct Position {
    line: usize,
    column: usize,
    offset: usize,
}

impl Position {
    pub fn new(line: usize, column: usize, offset: usize) -> Self {
        Self {
            line: line,
            column: column,
            offset: offset,
        }
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Span {
    start: Position,
    end: Position,
}

impl Span {
    pub fn new(start: &Position, end: &Position) -> Self {
        Self {
            start: start.clone(),
            end: end.clone(),
        }
    }
}

#[derive(Debug)]
#[allow(dead_code)]
pub struct Token {
    kind: TokenKind,
    lexeme: String,
    span: Span,
}

impl Token {
    pub fn new(kind: TokenKind, lexeme: &String, span: &Span) -> Self {
        Self {
            kind: kind,
            lexeme: lexeme.to_string(),
            span: span.clone(),
        }
    }
}
