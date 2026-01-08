use crate::sentence::token::Token;

#[derive(Debug, Clone)]
pub struct MultiwordToken {
    id_first: i32,
    id_last: i32,
    token: Token,
    // can contain only Typo=Yes
    feats: Option<String>,
}

impl MultiwordToken {
    pub fn new(
        id_first: i32,
        id_last: i32,
        form: String,
        feats: Option<String>,
        misc: String,
    ) -> Self {
        Self {
            id_first,
            id_last,
            token: Token::new(form, misc),
            feats,
        }
    }

    pub fn as_token(&self) -> &Token {
        &self.token
    }

    pub fn as_token_mut(&mut self) -> &mut Token {
        &mut self.token
    }
}
