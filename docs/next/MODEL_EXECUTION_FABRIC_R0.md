# Working Plan: Superior MI Model Execution Fabric R0

This is a post-Builder exploration document, not part of the Builder R1 qualification claim.

## Goal

Use Builder R1 to describe and verify systems that can invoke local AI models through different execution stacks without hard-coding a single backend into the structural substrate.

The same logical capability should be able to have multiple qualified implementations, for example:

- llama.cpp server / OpenAI-compatible HTTP;
- llama.cpp in-process/native integration;
- Hugging Face Transformers / PyTorch;
- ONNX Runtime;
- AIR;
- speech-recognition runtimes;
- TTS runtimes;
- later specialized CUDA/TensorRT/native kernels.

Builder remains the structural authority. Backend/runtime discovery does not become a second System IR.

## Proposed layers

### 1. Environment Observation

A read-only observer describes what exists on the current machine:

- CPU/GPU/RAM and relevant accelerators;
- installed execution stacks and versions;
- reachable local inference endpoints;
- available content-addressed model artifacts;
- runtime capabilities actually supported by each stack.

The result is an `EnvironmentSnapshot`: evidence used for planning, not structural truth.

### 2. Model Package / Dialect

Model-specific metadata should stay outside the universal Builder type vocabulary unless repeated evidence proves it universal.

A model package may describe:

- immutable weights artifact(s);
- tokenizer/config artifacts;
- modality;
- context limits;
- quantization/precision;
- architecture family;
- compatibility requirements;
- capabilities exposed when paired with a provider.

The model itself is not the provider. The provider is the stack/module that knows how to execute it.

### 3. Typed capabilities

Start with small stable interfaces such as:

```text
text.generate
text.embed
audio.transcribe
audio.synthesize
vision.describe
```

Each capability has an explicit contract. Stack-specific modules provide those capabilities.

### 4. Provider adapters

Examples:

```text
LlamaCppHttpProvider
LlamaCppNativeProvider
TransformersProvider
OnnxRuntimeProvider
AirProvider
WhisperProvider
ParakeetProvider
TtsProvider
```

Adapters translate a stable capability contract into one concrete runtime. They do not change System IR semantics.

### 5. Deployment Planner

The current Builder resolver intentionally refuses arbitrary provider choice when multiple active providers exist. Keep that invariant.

A deployment planner should instead:

1. inspect an `EnvironmentSnapshot`;
2. identify compatible provider/module candidates;
3. evaluate explicit policy/evidence such as memory, latency, quality, privacy or power;
4. propose the chosen provider through ordinary `GraphDelta` / explicit capability binding;
5. never mutate System IR directly.

The plan is derived and disposable. System IR remains canonical.

### 6. Qualification evidence

A `(model artifact, provider, environment)` combination should earn promotion through measurements rather than assumptions:

- load success;
- deterministic interface behavior where applicable;
- context/shape limits;
- latency and throughput;
- memory/VRAM use;
- failure behavior;
- cancellation;
- output contract compliance.

Evidence can later support environment-aware planning, but it must not silently become mutable structural truth.

## First proof target

Build one tiny system using the existing local-model environment:

```text
Text Input
   ↓
text.generate capability
   ↓
Chosen local provider
   ↓
Text Output
```

Then prove the architecture by swapping provider stacks while keeping the high-level capability contract unchanged.

Recommended sequence:

1. llama.cpp HTTP provider against an already running local endpoint;
2. a second provider path for the same `text.generate` capability;
3. environment snapshot and explicit planner selection;
4. identical Builder-level graph intent with different provider realization;
5. qualification evidence comparing the two paths;
6. unavailable stack/model combination must return a structured toolsmith/compatibility result, not arbitrary generated glue.

## Later compositions

Once text generation is stable, Builder can compose richer systems without changing its core authority model:

```text
microphone
  → audio.transcribe
  → text.generate
  → policy / tool capability
  → audio.synthesize
  → speaker
```

Or multiple-model cognition:

```text
input
  → router
  ├→ fast small model
  ├→ reasoning model
  ├→ embedding/retrieval model
  └→ specialist model
  → merge / verify
  → output
```

The important property is that these are typed systems made from replaceable providers, not a hard-coded chain of backend-specific scripts.

## Non-goals for the first iteration

- changing Builder R1's universal IR to contain every model concept;
- silently auto-selecting among ambiguous providers;
- allowing a model runtime to become structural authority;
- creating another registry for information already owned by `DefinitionRegistry`;
- rewriting AIR or llama.cpp;
- autonomous self-modification before evidence/promotion rules exist.
