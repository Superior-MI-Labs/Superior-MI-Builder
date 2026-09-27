# Linear Data Pipeline

`LinearDataPipeline` is the first canonical construction recipe.

It is a closed unary chain: source -> zero or more transforms -> final stage. The recipe accepts exact module keys and stable stage labels, derives only unambiguous sole ports, checks exact adjacent value types, then emits ordinary `AddInstance` and `AddRoute` GraphDelta operations.

It deliberately rejects capability requirements and effects. Those involve provider/authority choices and must not be hidden inside a dataflow convenience pattern.

Generated names:
- instance: `<scope>.stage.<label>`
- route: `<scope>.route.<from>_to_<to>`

Name collisions fail. The pattern never auto-renames.
