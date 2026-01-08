#[derive(Debug, Clone, Default)]
pub struct Token {
    pub form: String,
    pub misc: String,
}

impl Token {
    pub fn new(form: String, misc: String) -> Self {
        Self { form, misc }
    }
    pub fn with_form<S: Into<String>>(form: S) -> Self {
        Self::new(form.into(), String::new())
    }
    pub fn with_misc<S: Into<String>>(misc: S) -> Self {
        Self::new(String::new(), misc.into())
    }
    pub fn with_form_and_misc<SF: Into<String>, SM: Into<String>>(form: SF, misc: SM) -> Self {
        Self::new(form.into(), misc.into())
    }
    pub fn set_space_after(&mut self, space_after: bool) {
        todo!()
    }
}
