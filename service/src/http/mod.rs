//! This service's HTTP API, one directory per version. The error type, response
//! envelope, paging, ids and the session extractor come from `zerpto_core::http`.

mod id_kind;
pub mod manifest;
pub mod v1;

pub use id_kind::IdKind;
