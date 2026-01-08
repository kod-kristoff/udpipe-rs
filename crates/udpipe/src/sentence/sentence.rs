use crate::sentence::{empty_node::EmptyNode, multiword_token::MultiwordToken, word::Word};

#[derive(Debug)]
pub struct Sentence {
    comments: Vec<String>,
    pub words: Vec<Word>,
    pub multiword_tokens: Vec<MultiwordToken>,
    pub empty_nodes: Vec<EmptyNode>,
}

impl Default for Sentence {
    fn default() -> Self {
        Self::new()
    }
}
const ROOT_TOKEN: &str = "<root>";

impl Sentence {
    pub fn new() -> Self {
        Self {
            comments: Vec::new(),
            words: vec![Word::new(-1, ROOT_TOKEN)],
            multiword_tokens: Vec::new(),
            empty_nodes: Vec::new(),
        }
    }
    pub fn clear(&mut self) {
        self.comments.clear();
        self.words.clear();
        self.multiword_tokens.clear();
        self.empty_nodes.clear();
        self.words.push(Word::new(-1, ROOT_TOKEN));
    }
    pub fn is_empty(&self) -> bool {
        self.words.len() == 1
    }
    pub fn num_words(&self) -> usize {
        dbg!(&self.words);
        self.words.len()
    }
    pub fn num_empty_words(&self) -> usize {
        self.empty_nodes.len()
    }
    pub fn add_comment<S: Into<String>>(&mut self, comment: S) {
        self.comments.push(comment.into());
    }
    pub fn add_multiword_token(&mut self, mwt: MultiwordToken) {
        self.multiword_tokens.push(mwt);
    }
    pub fn add_empty_node(&mut self, empty_node: EmptyNode) {
        self.empty_nodes.push(empty_node);
    }
    pub fn add_word(&mut self, form: &str) -> &mut Word {
        let id = self.words.len();
        self.words.push(Word::new(id as i32, form));
        self.words.last_mut().unwrap()
    }
    pub fn set_head(&mut self, id: i32, head: i32, deprel: String) {
        assert!(id >= 0 && id < self.words.len() as i32);
        assert!(head < self.words.len() as i32);

        // Remove existing head
        if self.words[id as usize].head >= 0 {
            let whead = self.words[id as usize].head as usize;
            let children = &mut self.words[whead].children;
            let mut i = children.len();
            while i > 0 && children[(i - 1) as usize] >= id {
                if children[(i - 1) as usize] == id {
                    children.remove((i - 1) as usize);
                    break;
                }
                i -= 1;
            }

            // Set new head
            self.words[id as usize].head = head;
            self.words[id as usize].deprel = deprel;
            if head >= 0 {
                let children = &mut self.words[head as usize].children;
                let mut i = children.len();
                while i > 0 && children[i - 1] > id {
                    i -= 1;
                }
                if i == 0 || children[i - 1] < id {
                    children.insert(i, id);
                }
            }
        }
    }
}
