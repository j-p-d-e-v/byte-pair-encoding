use std::collections::{BTreeMap, HashMap};
pub type Token = Vec<u8>;
pub type Pair = (Token, Token);
pub type Pairs = BTreeMap<Pair, usize>;
pub type Corpus = Vec<Token>;
pub type MergeRules = Vec<Pair>;
pub type Vocabulary = Vec<Token>;
pub type Tokens = Vec<Token>;
pub type TokenIds = HashMap<Token, usize>;
