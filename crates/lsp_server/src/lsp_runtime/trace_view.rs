//! `sysmvp/traceScope` and `sysmvp/traceView`: what a view of an element's trace can show, for a
//! person to choose, and the edit that declares the view in the model.

use std::sync::Arc;

use sysml_query::resolved_slice::EditTarget;
use tower_lsp::jsonrpc::{Error, Result};
use views::trace_wire::{TraceScopeParams, TraceScopeResult, TraceViewParams, TraceViewResult};

use super::model_editing::{edit_error, refusal};
use super::Backend;
use crate::session::snapshot::ServerStateSnapshot;

impl Backend {
    pub(super) async fn sysmvp_trace_scope(
        &self,
        params: TraceScopeParams,
    ) -> Result<TraceScopeResult> {
        let (uri, state) = self.trace_state(&params.model_uri, params.project_uri.as_deref())?;
        // The whole trace is followed, which is too much work for the runtime.
        tokio::task::spawn_blocking(move || {
            views::trace::trace_scope(state.session.current(), uri.as_str(), &params.at)
        })
        .await
        .map_err(|_| Error::internal_error())
    }

    pub(super) async fn sysmvp_trace_view(
        &self,
        params: TraceViewParams,
    ) -> Result<TraceViewResult> {
        let (_, state) = self.trace_state(&params.model_uri, params.project_uri.as_deref())?;
        let planning = Arc::clone(&state);
        let edit = tokio::task::spawn_blocking(move || {
            let model = planning.session.current();
            if params.model_digest != model.publication().model_digest().to_string() {
                return Err(Error::content_modified());
            }
            let choice = views::trace::trace_view_choice(model, &params)
                .ok_or_else(|| refusal("unresolved", "The element is no longer in the model."))?;
            language_service::model_editing::model_edit(
                &ServerStateSnapshot::new(&planning, false),
                EditTarget::AddTraceView(choice),
                Some(params.name.trim()),
            )
            .map_err(edit_error)
        })
        .await
        .map_err(|_| Error::internal_error())??;
        let view = edit.created.ok_or_else(Error::internal_error)?;
        self.apply_edits(&state, edit.edits).await?;
        Ok(TraceViewResult {
            view: view.qualified_name,
        })
    }
}
