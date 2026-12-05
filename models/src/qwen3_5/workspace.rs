// SPDX-License-Identifier: MIT
//! Geometry of one owner-charged decode/prompt scratch Mapping. No allocator.
use super::image::Schema;
use modelos_core::gpu::{program::MAX_PARAMETERS, Error, Result};
use modelos_core::memory::state::transfer::MappedRange;
use modelos_core::model::graph::Graph;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Buffer {
    MtpTarget,
    Residual,
    Hidden,
    Packed,
    QuantFp8,
    GateBa,
    Qkv,
    Z,
    A,
    B,
    Value,
    Normalized,
    Rstd,
    Query,
    Key,
    Gate,
    KeyDiv,
    ValueDiv,
    KeyFp8,
    ValueFp8,
    Attention,
    GateUp,
    Activation,
    QuantFp4,
    Logits,
    LogitsFloat,
    ScaleFp4,
    Fp8Workspace,
    GateWorkspace,
    AttentionPartial,
    AttentionLse,
    SamplePartial,
    Semaphores,
    Tokens,
    Zeros,
    PromptQ,
    PromptK,
    PromptV,
    PromptQNorm,
    PromptKNorm,
    PromptG,
    PromptBeta,
    PromptCumulative,
    PromptA,
    PromptW,
    PromptU,
    PromptVNew,
    PromptH,
    HeadHidden,
    MtpConcat,
    MtpWorkspace,
}
pub const COUNT: usize = Buffer::MtpWorkspace as usize + 1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    rows: u32,
    sample_rows: u32,
    requests: u32,
    chunks: u32,
    prompt: bool,
    bytes: u64,
    offsets: [u64; COUNT],
    sizes: [u64; COUNT],
    facts: [[u8; 4]; 7],
}


impl Layout {
    /// One owner reserves the maximum arena once. Row/chunk views for a
    /// particular drained round never create another Mapping or allocation.
    pub fn maximum(schema: &Schema<'_>, graph: &Graph<'_>) -> Result<Self> {
        let f = schema.facts();
        let chunk = schema.program.fact(0);
        let rows = schema.recipe.rows(b"gdn_prompt").max().ok_or(Error::Missing)?.min(f.rows);
        Self::for_shape(schema, graph, rows, Some((f.batch, rows.div_ceil(chunk) + f.batch - 1)))
    }
    /// Original matrix rows, with a prompt's live Requests and chunk count.
    pub fn for_shape(schema: &Schema<'_>, graph: &Graph<'_>, rows: u32, prompt: Option<(u32, u32)>) -> Result<Self> {
        let (requests, chunks) = prompt.unwrap_or((rows, 0));
        let prompt = prompt.is_some();
        let sample_rows = if prompt { schema.recipe.physical_rows(b"sample", requests)? } else { rows };
        let mut semaphores = u64::from(sample_rows) * 4;
        let mut workspace = 1;
        let mtp = schema.mtp();
        for weight in super::mtp::Weight::ALL {
            workspace = workspace.max(mtp.projection(weight, sample_rows)?.workspace_bytes(sample_rows));
            if prompt {
                let projection = mtp.projection(weight, rows)?;
                workspace = workspace.max(projection.workspace_bytes(rows));
                if projection.mode == 4 {
                    let entry: &[u8] = if projection.variant == 0 { b"gemm_t128x64_k64" } else { b"gemm_t256x64_k32" };
                    let args = [rows.into(), projection.columns.into(), projection.inner.into(), 2, 4];
                    semaphores = semaphores.max(schema.recipe.launch_frame::<MAX_PARAMETERS>(schema.recipe.entry(entry)?, &args, &[0; 4])?.semaphore_bytes);
                }
            }
        }
        // Only round data crosses into the Image's buffer declarations:
        // sample rows, chunks, prompt rows/head rows, attention splits, and
        // the original projection recipes' dynamic workspaces.
        let facts = [sample_rows, chunks, if prompt { rows } else { 0 },
            if prompt { sample_rows } else { 0 },
            if prompt && rows > 16 { 1 } else { schema.facts().attention_maximum },
            semaphores as u32, workspace as u32].map(u32::to_le_bytes);
        let graph = graph.with_facts(&facts);
        let mut offsets = [0; COUNT];
        let mut sizes = [0; COUNT];
        let bytes = graph.layout(rows, &mut offsets, &mut sizes).map_err(Error::from)?;
        Ok(Self { rows, sample_rows, requests, chunks,
            prompt, bytes: (bytes + 255) & !255, sizes, facts, offsets })
    }
    pub fn offsets(&self) -> &[u64; COUNT] {
        &self.offsets
    }
    pub fn facts(&self) -> &[[u8; 4]; 7] {
        &self.facts
    }
    pub fn shape(&self) -> (u32, Option<(u32, u32)>) {
        (self.rows, self.prompt.then_some((self.requests, self.chunks)))
    }
    pub fn rows(&self) -> u32 {
        self.rows
    }
    pub fn sample_rows(&self) -> u32 {
        self.sample_rows
    }
    pub fn is_prompt(&self) -> bool {
        self.prompt
    }
    pub fn bytes(&self) -> u64 {
        self.bytes
    }
    pub fn view<'a>(&self, range: MappedRange<'a>, buffer: Buffer) -> MappedRange<'a> {
        let index = buffer as usize;
        range.sub(self.offsets[index], self.sizes[index])
    }
}
