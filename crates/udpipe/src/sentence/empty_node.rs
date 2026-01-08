#[derive(Debug, Clone)]
pub struct EmptyNode {
    pub id: i32,
    pub index: i32,
    form: String,
    lemma: String,
    upostag: Option<String>,
    xpostag: Option<String>,
    feats: Option<String>,
    deps: Option<String>,
    misc: Option<String>,
}

impl EmptyNode {
    pub fn new(id: i32, index: i32, form: String, lemma: String) -> Self {
        Self {
            id,
            index,
            form,
            lemma,
            upostag: None,
            xpostag: None,
            feats: None,
            deps: None,
            misc: None,
        }
    }

    pub fn set_upostag<S: Into<String>>(&mut self, s: S) {
        self.upostag = Some(s.into());
    }
    pub fn set_xpostag<S: Into<String>>(&mut self, s: S) {
        self.xpostag = Some(s.into());
    }
    pub fn set_feats<S: Into<String>>(&mut self, s: S) {
        self.feats = Some(s.into());
    }
    pub fn set_deps<S: Into<String>>(&mut self, s: S) {
        self.deps = Some(s.into());
    }
    pub fn set_misc<S: Into<String>>(&mut self, s: S) {
        self.misc = Some(s.into());
    }
}
