use crate::{
    special_tokens::SpecialTokens,
    types::{Corpus, MergeRules, Pair, Pairs, Token, Vocabulary},
};

#[derive(Debug, Clone)]
pub struct BpeTrainingResult {
    pub merged_rules: MergeRules,
    pub vocabulary: Vocabulary,
    pub special_tokens: SpecialTokens,
}
#[derive(Debug, Clone)]
pub struct BpeTraining {
    merged_rules: MergeRules,
    vocabulary: Vocabulary,
    corpus: Corpus,
}

impl BpeTraining {
    pub fn new(input: &str) -> Self {
        let corpus = input
            .as_bytes()
            .iter()
            .map(|i| vec![i.to_owned()])
            .collect::<Corpus>();

        Self {
            merged_rules: MergeRules::new(),
            vocabulary: Vocabulary::new(),
            corpus,
        }
    }

    pub fn generate_pairs(&self) -> Pairs {
        let mut pairs: Pairs = Pairs::new();
        let mut current_index: usize = 0;
        loop {
            let next_index = current_index + 1;

            if let Some(current_value) = self.corpus.get(current_index)
                && let Some(next_value) = self.corpus.get(next_index)
            {
                let pair: Pair = (current_value.to_owned(), next_value.to_owned());
                pairs.entry(pair).and_modify(|i| *i += 1).or_insert(1);
            } else {
                break;
            }
            current_index += 1;
        }
        pairs
    }
    pub fn run(&mut self, vocabulary_size: usize) -> Result<BpeTrainingResult, String> {
        for item in self.corpus.clone() {
            self.add_vocabulary(&item);
        }
        loop {
            let pairs: Pairs = self.generate_pairs();
            if pairs.is_empty() {
                break;
            }
            let pair: Pair = match pairs
                .iter()
                .max_by(|a, b| a.1.cmp(b.1))
                .map(|item| item.0.to_owned())
            {
                Some(p) => p,
                None => break,
            };
            self.add_merge_rule(&pair);
            let corpus: Corpus = self.corpus.clone();
            let mut piter = corpus.iter().peekable();
            let mut tmp_corpus: Corpus = Vec::new();
            while let Some(a) = piter.next() {
                if let Some(b) = piter.peek() {
                    let mut token: Token = Vec::new();
                    let mut a = a.to_owned();
                    let mut b = b.to_owned().to_owned();
                    if pair == (a.to_owned(), b.to_owned()) {
                        token.append(&mut a);
                        token.append(&mut b);
                        self.add_vocabulary(&token);
                        tmp_corpus.push(token);
                        piter.next();
                        continue;
                    }
                }
                tmp_corpus.push(a.to_owned());
            }
            self.corpus = tmp_corpus;
            if self.vocabulary.len() >= vocabulary_size {
                break;
            }
        }
        let special_tokens = self.add_special_tokens();
        Ok(BpeTrainingResult {
            merged_rules: self.merged_rules.clone(),
            vocabulary: self.vocabulary.clone(),
            special_tokens,
        })
    }

    fn add_merge_rule(&mut self, pair: &Pair) {
        self.merged_rules.push(pair.clone());
    }

    fn add_special_tokens(&mut self) -> SpecialTokens {
        let bos_index = self.add_vocabulary(&SpecialTokens::get_bos());
        let eos_index = self.add_vocabulary(&SpecialTokens::get_eos());
        let pad_index = self.add_vocabulary(&SpecialTokens::get_pad());
        let unk_index = self.add_vocabulary(&SpecialTokens::get_unk());

        SpecialTokens {
            unk: unk_index - 1,
            bos: bos_index - 1,
            eos: eos_index - 1,
            pad: pad_index - 1,
        }
    }

    fn add_vocabulary(&mut self, value: &Vec<u8>) -> usize {
        if !self.vocabulary.contains(value) {
            self.vocabulary.push(value.to_owned());
        }
        self.vocabulary.len()
    }
}

#[cfg(test)]
pub mod case {
    use super::*;

    #[tokio::test]
    async fn test() {
        let input = "play player";
        let mut bl_bpe = BpeTraining::new(input);
        let _ = bl_bpe.run(12usize).expect("expected trained data result");
    }
}
