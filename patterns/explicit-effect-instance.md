# Explicit Effect Instance

`ExplicitEffectInstance` creates one module instance and an explicit complete set of effect grants.

The caller supplies the grants. Input order is canonicalized because grants are set-like, but duplicate grants are rejected. The requested set must exactly match the module's declared R1 effect set.

This pattern exists to make the authority boundary visible: declaration says what a module may request; construction names what this instance is authorized to request.
