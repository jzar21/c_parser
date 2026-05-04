#[derive(Debug, PartialEq)]
pub enum TokenKind {
    // keywords
    If,
    Else,
    While,
    Return,
    Int,
    Char,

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

    EOF,
}

#[derive(Clone, Debug)]
pub struct Position {
    pub line: usize,
    pub column: usize,
    pub offset: usize,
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

#[derive(Debug)]
pub struct Span {
    pub start: Position,
    pub end: Position,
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
pub struct Token {
    pub kind: TokenKind,
    pub lexeme: String,
    pub span: Span,
}
