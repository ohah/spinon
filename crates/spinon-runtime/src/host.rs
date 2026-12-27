mod document;

pub(crate) use document::{
    DocumentCollectCallback, DocumentCommitCallback, DocumentQueryCallback, HostDocumentBridge,
    RENDERER_OWNER, collect_callback, commit_callback, is_text_input, query_callback,
};

#[cfg(test)]
pub(crate) use document::DocumentBatchOperation;
