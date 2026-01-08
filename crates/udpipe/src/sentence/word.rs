use crate::sentence::token::Token;

#[derive(Debug, Clone)]
pub struct Word {
    pub id: i32,
    pub token: Token,
    pub lemma: String,
    pub upostag: String,
    pub xpostag: String,
    pub feats: String,
    pub head: i32,
    pub deprel: String,
    pub deps: String,
    pub children: Vec<i32>,
}

impl Word {
    pub fn new(id: i32, form: &str) -> Self {
        Self {
            id,
            token: Token::with_form(form),
            lemma: String::new(),
            upostag: String::new(),
            xpostag: String::new(),
            feats: String::new(),
            head: -1,
            deprel: String::new(),
            deps: String::new(),
            children: Vec::new(),
        }
    }

    pub fn as_token(&self) -> &Token {
        &self.token
    }

    pub fn as_token_mut(&mut self) -> &mut Token {
        &mut self.token
    }
}
