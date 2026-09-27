# Independent Replicas

`IndependentReplicas` expands one exact closed module into a requested non-zero number of independent instances.

Generated instances use `<scope>.replica.rNNNN` identities. The module may own state slots, but has no graph inputs, capability requirements, or external effects under this R1 recipe.

The pattern adds no shared state. Existing runtime identity `(InstanceId, state_slot)` therefore keeps each replica's mutable cells separate.
