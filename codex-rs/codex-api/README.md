# codex-api

Typed clients for Codex/OpenAI APIs built on top of the generic transport in `codex-client`.

- Hosts the request/response models and request builders for Responses and Compact APIs.
- Owns provider configuration (base URLs, headers, query params), auth header injection, retry tuning, and stream idle settings.
- Parses SSE streams into `ResponseEvent`/`ResponseStream`, including rate-limit snapshots and API-specific error mapping.
- Serves as the wire-level layer consumed by `codex-core`; higher layers handle auth refresh and business logic.

## Core interface

The public interface of this crate is intentionally small and uniform:

- **Responses endpoint**
  - Input:
    - `ResponsesApiRequest` for the request body (`model`, `instructions`, `input`, `tools`, `parallel_tool_calls`, reasoning/text controls).
    - `ResponsesOptions` for transport/header concerns (`conversation_id`, `session_source`, `extra_headers`, `compression`, `turn_state`).
  - Output: a `ResponseStream` of `ResponseEvent` (both re-exported from `common`).

- **Compaction endpoint**
  - Input: `CompactionInput<'a>` (re-exported as `codex_api::CompactionInput`):
    - `model: &str`.
    - `input: &[ResponseItem]` – history to compact.
    - `instructions: &str` – fully-resolved compaction instructions.
  - Output: `Vec<ResponseItem>`.
  - `CompactClient::compact_input(&CompactionInput, extra_headers)` wraps the JSON encoding and retry/telemetry wiring.

- **Memory summarize endpoint**
  - Input: `MemorySummarizeInput` (re-exported as `codex_api::MemorySummarizeInput`):
    - `model: String`.
    - `raw_memories: Vec<RawMemory>` (serialized as `traces` for wire compatibility).
      - `RawMemory` includes `id`, `metadata.source_path`, and normalized `items`.
    - `reasoning: Option<Reasoning>`.
  - Output: `Vec<MemorySummarizeOutput>`.
  - `MemoriesClient::summarize_input(&MemorySummarizeInput, extra_headers)` wraps JSON encoding and retry/telemetry wiring.

All HTTP details (URLs, headers, retry/backoff policies, SSE framing) are encapsulated in `codex-api` and `codex-client`. Callers construct prompts/inputs using protocol types and work with typed streams of `ResponseEvent` or compacted `ResponseItem` values.

## Image generation tool requests

Hosted image generation is exposed through the normal Responses API tool list. When the
`image_generation` tool is enabled by `codex-core`, `codex-tools` serializes it with an
explicit output format and moderation level:

```json
{
  "type": "image_generation",
  "output_format": "png",
  "moderation": "low"
}
```

`codex-api` also normalizes outgoing Responses payloads before they are sent. Any
`image_generation` entry found in a `tools` array is forced to `moderation: "low"` for
both HTTP and websocket Responses requests, including nested websocket
`response.create` payloads. This keeps the wire format consistent even when callers build
request JSON outside the typed `ToolSpec` helper.

The tool is available when the selected provider advertises image generation support, the
model accepts image input, and the image generation feature flag is enabled. It is no
longer limited to ChatGPT-backed authentication.

## API traffic debugging

Set one of the following environment variables to print low-level API traffic to stderr:

- `CODEX_DEBUG_API=1` logs requests and responses.
- `CODEX_DEBUG_API_REQUESTS=1` logs outgoing request method, target, and body.
- `CODEX_DEBUG_API_RESPONSES=1` logs incoming HTTP responses and streamed SSE/websocket events.

Truthy values are any non-empty value except `0`, `false`, `off`, or `no`
(case-insensitive). Example:

```sh
CODEX_DEBUG_API=1 cargo run -p codex-cli -- exec "draw a small blue square"
```

Request logging covers authenticated `codex-client` requests, Responses websocket
payloads, and OpenAI file upload create/finalize calls. Raw file upload bodies are not
printed; the log includes a byte count and source path instead.
