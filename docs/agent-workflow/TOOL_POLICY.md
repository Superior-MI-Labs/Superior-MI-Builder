# Agent Tool Policy

Tools are accelerators, not authorities.

## Graph/code navigation tools
A derived code graph such as Graphify may be used for navigation once repository size makes ordinary search expensive. Generated graph/index output must remain ignored/derived and may never override source, tests, ADRs, or System IR semantics.

## Coding-discipline packs
A discipline pack such as Ponytail may be used when it reinforces these repository rules: question whether code is needed, prefer existing mechanisms, keep dependencies minimal, and avoid speculative abstraction. If an external rule conflicts with this repository's architecture, this repository wins.

## New tools/plugins
Do not install tools merely because they are popular. Add one only when a repeated measurable failure exists and the tool addresses it. Record repository-wide mandatory tooling in an ADR or the bootstrap docs.

## Generated context
Summaries, code maps, embeddings, search indexes, and agent memory are disposable projections. They may improve navigation but are never canonical project state.
