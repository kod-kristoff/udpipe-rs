use std::io;

use crate::sentence::{
    empty_node::EmptyNode, input_format::InputFormat, multiword_token::MultiwordToken,
};

pub struct ConlluInputFormat {
    text: String,
    version: u8,
}

impl Default for ConlluInputFormat {
    fn default() -> Self {
        Self::new(2)
    }
}

const EMPTY: &str = "";
impl ConlluInputFormat {
    pub fn new(version: u8) -> Self {
        Self {
            text: String::new(),
            version,
        }
    }
}

const COLUMNS: [&str; 10] = [
    "ID", "FORM", "LEMMA", "UPOS", "XPOS", "FEATS", "HEAD", "DEPREL", "DEPS", "MISC",
];

impl InputFormat for ConlluInputFormat {
    fn next_sentence(
        &mut self,
        s: &mut crate::sentence::sentence::Sentence,
        error: &mut String,
    ) -> bool {
        error.clear();
        s.clear();
        let mut last_multiword_token = 0;

        let mut text = self.text.as_str();
        while !text.is_empty() {
            // read line
            let Some(line) = text.lines().next() else {
                break;
            };
            dbg!(line);

            text = &text[line.len()..];
            if text.len() >= 2 && &text[..2] == "\r\n" {
                text = &text[2..];
            } else if &text[..1] == "\n" {
                text = &text[1..];
            }
            if line.is_empty() {
                if s.is_empty() {
                    continue;
                }
                break;
            }

            if line.starts_with('#') {
                if s.is_empty() {
                    s.add_comment(line);
                }
                continue;
            }

            let tokens: Vec<&str> = line.split('\t').collect();
            if tokens.len() != 10 {
                error.push_str("The CoNLL-U line '");
                error.push_str(line);
                error.push_str("' does not contain 10 columns!");
                return false;
            }

            // Check that no column is empty and contains no spaces (except FORM, LEMMA and MISC in version >= 2)
            for i in 0..10 {
                if tokens[i].is_empty() {
                    error.push_str("The CoNLL-U line '");
                    error.push_str(line);
                    error.push_str("' contains empty column ");
                    error.push_str(COLUMNS[i]);
                    error.push('!');
                    return false;
                }
                if (self.version < 2 || (i != 1 && i != 2 && i != 9)) && tokens[i].contains(' ') {
                    error.push_str("The CoNLL-U line '");
                    error.push_str(line);
                    error.push_str("' contains spaces in column ");
                    error.push_str(COLUMNS[i]);
                    error.push('!');
                    return false;
                }
            }

            // handle multiword tokens
            if tokens[0].contains('-') {
                let (from_str, to_str) = tokens[0].split_once('-').unwrap();
                let from: i32 = match from_str.parse() {
                    Ok(n) => n,
                    Err(err) => {
                        error.push_str("Bad CoNLL-U id '");
                        error.push_str(from_str);
                        error.push_str("': ");
                        error.push_str(&err.to_string());
                        return false;
                    }
                };
                let to: i32 = match to_str.parse() {
                    Ok(n) => n,
                    Err(err) => {
                        error.push_str("Bad CoNLL-U id '");
                        error.push_str(to_str);
                        error.push_str("': ");
                        error.push_str(&err.to_string());
                        return false;
                    }
                };
                if from != s.num_words() as i32 {
                    error.push_str("Incorrect ID '");
                    error.push_str(from_str);
                    error.push_str("' of multiword token '");
                    error.push_str(line);
                    error.push_str("'!");
                    return false;
                }
                if to < from {
                    error.push_str("Incorrect range '");
                    error.push_str(tokens[0]);

                    error.push_str("' of multiword token '");
                    error.push_str(line);
                    error.push_str("'!");
                    return false;
                }
                if from <= last_multiword_token {
                    error.push_str("Multiword token '");
                    error.push_str(line);
                    error.push_str("' overlaps with the previous one!");
                    return false;
                }
                last_multiword_token = to;
                for i in 2..9 {
                    if self.version >= 2 && i == 5 {
                        // feats can be Typo=Yes in version >= 2
                        if (tokens[i].len() != 1 || !tokens[i].starts_with('_'))
                            && (tokens[i].len() != 8 || tokens[i] != "Typo=Yes")
                        {
                            error.push_str("Column ");
                            error.push_str(COLUMNS[i]);
                            error.push_str(" of an multi-word token '");
                            error.push_str(line);
                            error.push_str("' is not empty or Typo=Yes!");
                            return false;
                        }
                    } else {
                        if tokens[i] != "_" {
                            error.push_str("Column ");
                            error.push_str(COLUMNS[i]);
                            error.push_str(" of an multi-word token '");
                            error.push_str(line);
                            error.push_str("' is not empty!");
                            return false;
                        }
                    }
                }
                s.add_multiword_token(MultiwordToken::new(
                    from,
                    to,
                    tokens[1].into(),
                    if tokens[5] == "_" {
                        None
                    } else {
                        Some(tokens[5].into())
                    },
                    if tokens[9] == "_" {
                        None
                    } else {
                        Some(tokens[9].into())
                    },
                ));
                continue;
            }

            // Handle empty nodes
            if (self.version >= 2) && tokens[0].contains('.') {
                let (id_str, index_str) = tokens[0].split_once('.').unwrap();
                let id: i32 = match id_str.parse() {
                    Ok(n) => n,
                    Err(err) => {
                        error.push_str("Bad CoNLL-U empty node id '");
                        error.push_str(id_str);
                        error.push_str("': ");
                        error.push_str(&err.to_string());
                        return false;
                    }
                };
                let index: i32 = match index_str.parse() {
                    Ok(n) => n,
                    Err(err) => {
                        error.push_str("Bad CoNLL-U empty node id '");
                        error.push_str(index_str);
                        error.push_str("': ");
                        error.push_str(&err.to_string());
                        return false;
                    }
                };
                if id != (s.num_words() - 1) as i32 {
                    error.push_str("Incorrect ID '");
                    error.push_str(id_str);
                    error.push_str("' of empty node token '");
                    error.push_str(line);
                    error.push_str("'!");
                    return false;
                }
                if !((s.num_empty_words() == 0 && index == 1)
                    || (s.num_empty_words() != 0
                        && s.empty_nodes.last().unwrap().id < id
                        && index == 1)
                    || (!s.empty_nodes.is_empty()
                        && s.empty_nodes.last().unwrap().id == id
                        && index == s.empty_nodes.last().unwrap().index + 1))
                {
                    error.push_str("Incorrect ID index '");
                    error.push_str(index_str);
                    error.push_str("' of empty node token '");
                    error.push_str(line);
                    error.push_str("'!");
                    return false;
                }
                for i in 6..8 {
                    if (tokens[i] != "_") {
                        error.push_str("Column ");
                        error.push_str(COLUMNS[i]);
                        error.push_str(" of an empty node token '");
                        error.push_str(line);
                        error.push_str("' is not an empty!");
                        return false;
                    }
                }

                let mut empty_node = EmptyNode::new(id, index, tokens[1].into(), tokens[2].into());
                if tokens[3] != "_" {
                    empty_node.set_upostag(tokens[3]);
                }
                if tokens[4] != "_" {
                    empty_node.set_xpostag(tokens[4]);
                }
                if tokens[5] != "_" {
                    empty_node.set_feats(tokens[5]);
                }
                if tokens[8] != "_" {
                    empty_node.set_deps(tokens[8]);
                }
                if tokens[9] != "_" {
                    empty_node.set_misc(tokens[9]);
                }
                s.add_empty_node(empty_node);
                continue;
            }

            // Parse word ID and head
            let id: i32 = match tokens[0].parse() {
                Ok(n) => n,
                Err(err) => {
                    error.push_str("Bad CoNLL-U id: ");
                    error.push_str(&err.to_string());
                    return false;
                }
            };
            dbg!(id);
            dbg!(s.num_words());
            if id != s.num_words() as i32 {
                error.push_str("Incorrect ID '");
                error.push_str(tokens[0]);
                error.push_str("' of CoNLL-U line '");
                error.push_str(line);
                error.push_str("'!");
                return false;
            }

            let head: i32 = if tokens[6] == "_" {
                -1
            } else {
                match tokens[6].parse::<i32>() {
                    Ok(head) if head < 0 => {
                        error.push_str("Numeric head value '");
                        error.push_str(tokens[0]);
                        error.push_str("' cannot be negative!");
                        return false;
                    }
                    Ok(head) => head,
                    Err(err) => {
                        error.push_str("Bad CoNLL-U head: ");
                        error.push_str(&err.to_string());
                        return false;
                    }
                }
            };

            // Add new word
            let word = s.add_word(tokens[1]);
            word.lemma.push_str(tokens[2]);
            if tokens[3] != "_" {
                word.upostag.push_str(tokens[3]);
            }
            if tokens[4] != "_" {
                word.xpostag.push_str(tokens[4]);
            }
            if tokens[5] != "_" {
                word.feats.push_str(tokens[5]);
            }
            word.head = head;
            if tokens[7] != "_" {
                word.deprel.push_str(tokens[7]);
            }
            if tokens[8] != "_" {
                word.deps.push_str(tokens[8]);
            }
            if tokens[9] != "_" {
                word.misc.push_str(tokens[9]);
            }
            dbg!(&s);
        }

        // Check that we got word for the last multiword token
        if last_multiword_token >= s.num_words() as i32 {
            error.push_str("There are words missing for multiword token '");
            error.push_str(&s.multiword_tokens.last().unwrap().form);
            error.push_str("'!");
            return false;
        }

        // Set heads correctly
        let num_words = s.num_words();
        // let mut new_heads = Vec::new();
        for i in 0..num_words {
            let word_id = s.words[i].id;
            let word_head = s.words[i].head;
            if word_id > 0 && word_head >= 0 {
                if word_head >= num_words as i32 {
                    let word = &s.words[i];
                    error.push_str("Node ID '");
                    error.push_str(&word.id.to_string());
                    error.push_str("' form '");
                    error.push_str(&word.form);
                    error.push_str("' has too large head: '");
                    error.push_str(&word.head.to_string());
                    error.push_str("'!");
                    return false;
                }
                let deprel = s.words[i].deprel.clone();
                s.set_head(word_id, word_head, deprel);
            }
        }
        // for word in &mut s.words {
        //     if word.id > 0 && word.head >= 0 {
        //         if word.head >= num_words {
        //             error.push_str("Node ID '");
        //             error.push_str(&word.id.to_string());
        //             error.push_str("' form '");
        //             error.push_str(&word.form);
        //             error.push_str("' has too large head: '");
        //             error.push_str(&word.head.to_string());
        //             error.push_str("'!");
        //             return false;
        //         }
        //         s.set_head(word.id, word.head, &word.deprel);
        //     }
        // }

        !s.is_empty()
    }
    fn reset_document(&mut self, id: &str) {
        todo!()
    }
    fn set_text_make_copy(&mut self, text: &str, make_copy: bool) {
        dbg!(&make_copy);
        self.text.clear();
        self.text.push_str(text);
    }
    fn read_block(&self, is: &mut dyn std::io::BufRead, block: &mut String) -> bool {
        getpara(is, block)
    }
}

fn getpara(is: &mut dyn io::BufRead, para: &mut String) -> bool {
    para.clear();
    loop {
        // dbg!(&para);
        let prev_len = para.len();
        match is.read_line(para) {
            Ok(0) => {
                return !para.is_empty();
            }
            Ok(_) => {
                if !para.ends_with('\n') {
                    para.push('\n');
                }
                if para.len() - prev_len <= 1 {
                    break;
                }
            }
            Err(err) => todo!("handle err='{err}"),
        }
    }
    true
}
