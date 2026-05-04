#[derive(Debug)]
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

#[derive(Debug)]
pub struct Span {
    pub start: Position,
    pub end: Position,
}

#[derive(Debug)]
pub struct Token {
    pub kind: TokenKind,
    pub lexeme: String,
    pub span: Span,
}
