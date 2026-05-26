use crate::{
    special_tokens::SpecialTokens,
    training::BpeTrainingResult,
    types::{Corpus, Tokens},
};

#[derive(Debug, Clone)]
pub struct ByteBpeRuntimeEncoding {}

impl ByteBpeRuntimeEncoding {
    pub fn run(input: &str, trained_data: &BpeTrainingResult) -> Result<Tokens, String> {
        let mut rt_corpus = input
            .as_bytes()
            .iter()
            .map(|i| vec![i.to_owned()])
            .collect::<Corpus>();
        let mut tokens: Tokens = Vec::new();
        tokens.push(SpecialTokens::get_bos());
        for tmr_pair in &trained_data.merged_rules {
            let mut tmp_corpus: Corpus = Corpus::new();
            let mut iter = rt_corpus.iter().peekable();

            while let Some(rt_current) = iter.next() {
                let rt_next_peek = iter.peek();
                if let Some(rt_next) = rt_next_peek
                    && tmr_pair == &(rt_current.to_owned(), rt_next.to_owned().to_owned())
                {
                    let mut pair: Vec<u8> = Vec::new();
                    pair.append(&mut rt_current.to_owned());
                    pair.append(&mut rt_next.to_owned().to_owned());
                    tmp_corpus.push(pair);
                    iter.next();
                } else {
                    tmp_corpus.push(rt_current.to_owned());
                }
            }
            if !tmp_corpus.is_empty() {
                rt_corpus = tmp_corpus.to_vec();
            }
        }
        tokens.append(&mut rt_corpus);
        tokens.push(SpecialTokens::get_eos());
        Ok(tokens)
    }
}

#[cfg(test)]
pub mod case {

    use crate::{training::BpeTraining, vocabulary::BpeVocabulary};

    use super::*;

    #[tokio::test]
    async fn test_bl_runtime() {
        let input = "play player playing";
        let mut bpe_training = BpeTraining::new(input);
        let trained_data = bpe_training.run(17).expect("expecting trained data");
        let input = "pae, play player best";
        let runtime_result =
            ByteBpeRuntimeEncoding::run(input, &trained_data).expect("expecting runtime tokens");
        let vocabulary = BpeVocabulary::new(&trained_data.vocabulary, &trained_data.special_tokens);

        let token_ids = runtime_result
            .iter()
            .map(|token| vocabulary.get_id_by_token(token))
            .collect::<Vec<usize>>();

        let tokens = token_ids
            .iter()
            .map(|token_id| vocabulary.get_token_by_id(token_id))
            .collect::<Tokens>();

        let output = tokens
            .iter()
            .map(|t| String::from_utf8_lossy(t).to_string())
            .collect::<Vec<String>>()
            .join("");

        assert!(!output.is_empty())
    }
}
