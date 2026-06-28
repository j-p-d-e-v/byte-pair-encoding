use crate::{
    special_tokens::SpecialTokens,
    types::{Token, TokenIds, Vocabulary},
};

#[derive(Debug, Clone)]
pub struct BpeVocabulary {
    token_ids_mapping: TokenIds,
    special_tokens: SpecialTokens,
}

impl BpeVocabulary {
    pub fn new(vocabulary: &Vocabulary, special_tokens: &SpecialTokens) -> Self {
        let token_ids_mapping: TokenIds = vocabulary
            .iter()
            .enumerate()
            .map(|(index, value)| (value.to_owned(), index))
            .collect::<TokenIds>();
        Self {
            token_ids_mapping,
            special_tokens: special_tokens.to_owned(),
        }
    }

    pub fn get_token_ids(&self) -> &TokenIds {
        &self.token_ids_mapping
    }

    pub fn get_id_by_token(&self, value: &Token) -> usize {
        match self.token_ids_mapping.get(value) {
            Some(token_id) => token_id.to_owned(),
            None => self.special_tokens.unk,
        }
    }

    pub fn get_token_by_id(&self, token_id: &usize) -> Token {
        match self
            .token_ids_mapping
            .iter()
            .find(|(_, id)| id == &token_id)
            .map(|(token, _)| token.to_owned())
        {
            Some(token) => token,
            None => SpecialTokens::get_unk().to_vec(),
        }
    }
}
