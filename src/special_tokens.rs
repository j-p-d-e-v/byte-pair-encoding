const ST_BOS: &[u8; 5] = b"<BOS>";
const ST_EOS: &[u8; 5] = b"<EOS>";
const ST_PAD: &[u8; 5] = b"<PAD>";
const ST_UNK: &[u8; 5] = b"<UNK>";

#[derive(Debug, Clone)]
pub struct SpecialTokens {
    // Uknown token fallback
    pub unk: usize,
    // Beginning Of Sequence
    pub bos: usize,
    // End of Sequence
    pub eos: usize,
    // Padding Token
    pub pad: usize,
}

impl SpecialTokens {
    pub fn get_unk() -> Vec<u8> {
        ST_UNK.to_vec()
    }
    pub fn get_bos() -> Vec<u8> {
        ST_BOS.to_vec()
    }
    pub fn get_eos() -> Vec<u8> {
        ST_EOS.to_vec()
    }
    pub fn get_pad() -> Vec<u8> {
        ST_PAD.to_vec()
    }
}
