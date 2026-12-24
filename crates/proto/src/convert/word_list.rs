use vyrds_lexicon::ListId;

use super::ConvertError;
use crate::v1;

impl From<ListId> for v1::WordListId {
    fn from(id: ListId) -> v1::WordListId {
        v1::WordListId {
            version: id.version,
            hash: id.hash.to_vec(),
        }
    }
}

impl TryFrom<&v1::WordListId> for ListId {
    type Error = ConvertError;

    fn try_from(message: &v1::WordListId) -> Result<ListId, ConvertError> {
        let hash = <[u8; 32]>::try_from(message.hash.as_slice()).map_err(|_| {
            ConvertError::HashLength {
                length: message.hash.len(),
            }
        })?;
        Ok(ListId {
            version: message.version,
            hash,
        })
    }
}
