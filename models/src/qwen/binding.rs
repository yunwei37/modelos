// SPDX-License-Identifier: MIT
//! Shared Qwen Image binding; family data contains only tensor semantics.
use modelos_core::image::{Error, NativeBinding, Result};
use modelos_core::model::graph::Graph;
pub struct Model<'a, Family = modelos_core::gpu::program::Recipe<'a>> {
    pub binding: NativeBinding<'a>,
    pub(crate) family: Family,
    graph: Graph<'a>,
}
impl<'a, Family> Model<'a, Family> {
    pub fn new(binding: NativeBinding<'a>, family: Family) -> Result<Self> {
        let bytes = binding
            .directory()
            .tensor_inline_named(b"modelos.arch")
            .map_err(|_| Error::Invalid)?
            .ok_or(Error::Missing)?;
        let graph = Graph::parse(bytes).map_err(|_| Error::Invalid)?;
        Ok(Self {
            binding,
            family,
            graph,
        })
    }
    pub fn architecture(&self) -> Graph<'a> {
        self.graph
    }
}
