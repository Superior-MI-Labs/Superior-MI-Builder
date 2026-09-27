use core::fmt;
use std::collections::BTreeMap;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

use smi_ir::{
    CoreEffectResult, CoreInstance, CoreOperation, CoreProgram, CoreValueId, EffectRef, FieldName,
    GraphRevision, InstanceId, RuntimeValue, Sha256Digest, ValueType,
};

/// Instance-local identity of one authoritative mutable state cell.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StateCellKey {
    instance: InstanceId,
    slot: FieldName,
}

impl StateCellKey {
    #[must_use]
    pub const fn new(instance: InstanceId, slot: FieldName) -> Self {
        Self { instance, slot }
    }

    #[must_use]
    pub const fn instance(&self) -> &InstanceId {
        &self.instance
    }

    #[must_use]
    pub const fn slot(&self) -> &FieldName {
        &self.slot
    }
}

/// Mutable runtime state owned by the reference runtime.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RuntimeState {
    cells: BTreeMap<StateCellKey, RuntimeValue>,
}

impl RuntimeState {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            cells: BTreeMap::new(),
        }
    }

    #[must_use]
    pub fn get(&self, key: &StateCellKey) -> Option<&RuntimeValue> {
        self.cells.get(key)
    }

    /// Iterates state cells in canonical `(InstanceId, state_slot)` order for diagnostics and
    /// deterministic simulation evidence.
    pub fn cells(&self) -> impl Iterator<Item = (&StateCellKey, &RuntimeValue)> {
        self.cells.iter()
    }

    fn insert(&mut self, key: StateCellKey, value: RuntimeValue) -> Option<RuntimeValue> {
        self.cells.insert(key, value)
    }
}

/// Explicit request sent across the runtime-to-host effect boundary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EffectRequest {
    instance: InstanceId,
    effect: EffectRef,
    arguments: Vec<RuntimeValue>,
}

impl EffectRequest {
    #[must_use]
    pub const fn new(
        instance: InstanceId,
        effect: EffectRef,
        arguments: Vec<RuntimeValue>,
    ) -> Self {
        Self {
            instance,
            effect,
            arguments,
        }
    }

    #[must_use]
    pub const fn instance(&self) -> &InstanceId {
        &self.instance
    }

    #[must_use]
    pub const fn effect(&self) -> &EffectRef {
        &self.effect
    }

    #[must_use]
    pub fn arguments(&self) -> &[RuntimeValue] {
        &self.arguments
    }
}

/// Host-side effect failure. The runtime records the failure boundary but does not invent retries.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EffectHostError(String);

impl EffectHostError {
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }

    #[must_use]
    pub fn message(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for EffectHostError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for EffectHostError {}

/// Host authority capable of executing only explicitly requested effects.
pub trait EffectHost {
    /// Executes one effect request and returns ordered contract outputs.
    ///
    /// # Errors
    /// Returns [`EffectHostError`] when the host refuses or cannot complete the effect.
    fn invoke(&mut self, request: &EffectRequest) -> Result<Vec<RuntimeValue>, EffectHostError>;
}

/// Host that rejects every effect. Useful for proving a program is pure.
#[derive(Clone, Copy, Debug, Default)]
pub struct RejectEffects;

impl EffectHost for RejectEffects {
    fn invoke(&mut self, request: &EffectRequest) -> Result<Vec<RuntimeValue>, EffectHostError> {
        Err(EffectHostError::new(format!(
            "effect '{}' requested by '{}' but no effect host is configured",
            request.effect(),
            request.instance()
        )))
    }
}

/// Cooperative cancellation shared with an executing reference runtime.
#[derive(Clone, Debug, Default)]
pub struct CancellationToken(Arc<AtomicBool>);

impl CancellationToken {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// Deterministic execution trace event emitted by the reference runtime.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TraceEvent {
    RunStarted {
        source_revision: GraphRevision,
        program_sha256: Sha256Digest,
    },
    InstanceStarted {
        instance: InstanceId,
    },
    StateRead {
        instance: InstanceId,
        slot: FieldName,
        value: RuntimeValue,
    },
    StateWrite {
        instance: InstanceId,
        slot: FieldName,
        previous: Option<RuntimeValue>,
        value: RuntimeValue,
    },
    EffectCall {
        instance: InstanceId,
        effect: EffectRef,
        arguments: Vec<RuntimeValue>,
        results: Vec<RuntimeValue>,
    },
    InstanceCompleted {
        instance: InstanceId,
        outputs: Vec<(FieldName, RuntimeValue)>,
    },
    Cancelled,
    RunCompleted,
}

/// Ordered immutable trace of one execution attempt.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ExecutionTrace {
    events: Vec<TraceEvent>,
}

impl ExecutionTrace {
    #[must_use]
    pub const fn new(events: Vec<TraceEvent>) -> Self {
        Self { events }
    }

    #[must_use]
    pub fn events(&self) -> &[TraceEvent] {
        &self.events
    }
}

/// Outputs produced by one executed module instance.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InstanceOutputs {
    instance: InstanceId,
    values: Vec<(FieldName, RuntimeValue)>,
}

impl InstanceOutputs {
    #[must_use]
    pub const fn new(instance: InstanceId, values: Vec<(FieldName, RuntimeValue)>) -> Self {
        Self { instance, values }
    }

    #[must_use]
    pub const fn instance(&self) -> &InstanceId {
        &self.instance
    }

    #[must_use]
    pub fn values(&self) -> &[(FieldName, RuntimeValue)] {
        &self.values
    }

    #[must_use]
    pub fn get(&self, name: &FieldName) -> Option<&RuntimeValue> {
        self.values
            .binary_search_by(|(field, _)| field.cmp(name))
            .ok()
            .map(|index| &self.values[index].1)
    }
}

/// Successful result of one reference execution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutionResult {
    outputs: Vec<InstanceOutputs>,
    trace: ExecutionTrace,
}

impl ExecutionResult {
    #[must_use]
    pub const fn new(outputs: Vec<InstanceOutputs>, trace: ExecutionTrace) -> Self {
        Self { outputs, trace }
    }

    #[must_use]
    pub fn outputs(&self) -> &[InstanceOutputs] {
        &self.outputs
    }

    #[must_use]
    pub const fn trace(&self) -> &ExecutionTrace {
        &self.trace
    }

    #[must_use]
    pub fn instance_outputs(&self, instance: &InstanceId) -> Option<&InstanceOutputs> {
        self.outputs
            .iter()
            .find(|entry| entry.instance() == instance)
    }
}

/// Runtime failure with a trace of every state/effect transition completed before failure.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutionFailure {
    error: RuntimeError,
    trace: ExecutionTrace,
}

impl ExecutionFailure {
    #[must_use]
    pub const fn error(&self) -> &RuntimeError {
        &self.error
    }

    #[must_use]
    pub const fn trace(&self) -> &ExecutionTrace {
        &self.trace
    }
}

/// Deterministic reference-runtime failure.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RuntimeError {
    Cancelled,
    MissingInputValue {
        instance: InstanceId,
        input: FieldName,
    },
    MissingState {
        instance: InstanceId,
        slot: FieldName,
    },
    StateTypeMismatch {
        instance: InstanceId,
        slot: FieldName,
    },
    MissingValue {
        instance: InstanceId,
        value: CoreValueId,
    },
    OperationTypeMismatch {
        instance: InstanceId,
        value: CoreValueId,
        expected: ValueType,
    },
    ArithmeticOverflow {
        instance: InstanceId,
    },
    EffectNotGranted {
        instance: InstanceId,
        effect: EffectRef,
    },
    EffectHostFailed {
        instance: InstanceId,
        effect: EffectRef,
        message: String,
    },
    EffectResultCountMismatch {
        instance: InstanceId,
        effect: EffectRef,
    },
    EffectResultTypeMismatch {
        instance: InstanceId,
        effect: EffectRef,
        index: usize,
    },
    InvalidProgram {
        message: String,
    },
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cancelled => formatter.write_str("execution cancelled"),
            Self::MissingInputValue { instance, input } => {
                write!(formatter, "missing routed input '{instance}.{input}'")
            }
            Self::MissingState { instance, slot } => {
                write!(
                    formatter,
                    "state '{instance}.{slot}' has not been initialized"
                )
            }
            Self::StateTypeMismatch { instance, slot } => {
                write!(
                    formatter,
                    "state '{instance}.{slot}' has the wrong value type"
                )
            }
            Self::MissingValue { instance, value } => {
                write!(
                    formatter,
                    "instance '{instance}' is missing SSA value '{value}'"
                )
            }
            Self::OperationTypeMismatch {
                instance,
                value,
                expected,
            } => write!(
                formatter,
                "instance '{instance}' value '{value}' does not match {expected:?}"
            ),
            Self::ArithmeticOverflow { instance } => {
                write!(formatter, "integer overflow in instance '{instance}'")
            }
            Self::EffectNotGranted { instance, effect } => {
                write!(
                    formatter,
                    "effect '{effect}' is not granted to '{instance}'"
                )
            }
            Self::EffectHostFailed {
                instance,
                effect,
                message,
            } => write!(
                formatter,
                "effect '{effect}' for '{instance}' failed: {message}"
            ),
            Self::EffectResultCountMismatch { instance, effect } => write!(
                formatter,
                "effect '{effect}' for '{instance}' returned the wrong number of values"
            ),
            Self::EffectResultTypeMismatch {
                instance,
                effect,
                index,
            } => write!(
                formatter,
                "effect '{effect}' for '{instance}' returned the wrong type at output {index}"
            ),
            Self::InvalidProgram { message } => {
                write!(formatter, "invalid Core program: {message}")
            }
        }
    }
}

impl std::error::Error for RuntimeError {}

/// Stateful deterministic interpreter for derived Core IR.
#[derive(Clone, Debug, Default)]
pub struct ReferenceRuntime {
    state: RuntimeState,
}

impl ReferenceRuntime {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            state: RuntimeState::new(),
        }
    }

    #[must_use]
    pub const fn from_state(state: RuntimeState) -> Self {
        Self { state }
    }

    #[must_use]
    pub const fn state(&self) -> &RuntimeState {
        &self.state
    }

    #[must_use]
    pub fn snapshot(&self) -> RuntimeState {
        self.state.clone()
    }

    /// Seeds or replaces one instance-local state cell after checking its Core contract.
    ///
    /// # Errors
    /// Returns [`RuntimeError`] when the instance/slot does not exist or the value type is wrong.
    pub fn seed_state(
        &mut self,
        program: &CoreProgram,
        instance: &InstanceId,
        slot: &FieldName,
        value: RuntimeValue,
    ) -> Result<Option<RuntimeValue>, RuntimeError> {
        let core_instance =
            program
                .instance(instance)
                .ok_or_else(|| RuntimeError::InvalidProgram {
                    message: format!("unknown Core instance '{instance}'"),
                })?;
        let state_slot =
            core_instance
                .state_slot(slot)
                .ok_or_else(|| RuntimeError::MissingState {
                    instance: instance.clone(),
                    slot: slot.clone(),
                })?;
        if !value.matches_type(state_slot.value_type()) {
            return Err(RuntimeError::StateTypeMismatch {
                instance: instance.clone(),
                slot: slot.clone(),
            });
        }
        Ok(self
            .state
            .insert(StateCellKey::new(instance.clone(), slot.clone()), value))
    }

    /// Executes one complete Core program in deterministic instance/operation order.
    ///
    /// State writes and external effects are committed as they occur. Cancellation or later failure
    /// does not roll them back because arbitrary external effects may be irreversible. The returned
    /// failure trace is the authoritative receipt of completed transitions.
    ///
    /// # Errors
    /// Returns [`ExecutionFailure`] with the partial deterministic trace on cancellation or error.
    pub fn execute(
        &mut self,
        program: &CoreProgram,
        host: &mut impl EffectHost,
        cancellation: &CancellationToken,
    ) -> Result<ExecutionResult, ExecutionFailure> {
        if let Err(error) = program.validate() {
            return Err(ExecutionFailure {
                error: RuntimeError::InvalidProgram {
                    message: error.to_string(),
                },
                trace: ExecutionTrace::default(),
            });
        }
        let program_sha256 = program.digest().map_err(|error| ExecutionFailure {
            error: RuntimeError::InvalidProgram {
                message: error.to_string(),
            },
            trace: ExecutionTrace::default(),
        })?;
        let mut events = vec![TraceEvent::RunStarted {
            source_revision: program.source_revision().clone(),
            program_sha256,
        }];
        let mut routed_outputs = BTreeMap::new();
        let mut all_outputs = Vec::with_capacity(program.instances().len());
        for instance in program.instances() {
            let outputs = execute_instance(
                &mut self.state,
                instance,
                &mut routed_outputs,
                host,
                cancellation,
                &mut events,
            )?;
            all_outputs.push(outputs);
        }
        events.push(TraceEvent::RunCompleted);
        Ok(ExecutionResult::new(
            all_outputs,
            ExecutionTrace::new(events),
        ))
    }
}

fn execute_instance(
    state: &mut RuntimeState,
    instance: &CoreInstance,
    routed_outputs: &mut BTreeMap<(InstanceId, FieldName), RuntimeValue>,
    host: &mut impl EffectHost,
    cancellation: &CancellationToken,
    events: &mut Vec<TraceEvent>,
) -> Result<InstanceOutputs, ExecutionFailure> {
    check_cancelled(cancellation, events)?;
    events.push(TraceEvent::InstanceStarted {
        instance: instance.id().clone(),
    });
    let mut values = BTreeMap::new();
    bind_instance_inputs(instance, routed_outputs, &mut values, events)?;
    for operation in instance.implementation_ir().region().blocks()[0].operations() {
        check_cancelled(cancellation, events)?;
        execute_operation(state, instance, operation, &mut values, host, events)?;
    }
    let outputs = collect_instance_outputs(instance, &values, routed_outputs, events)?;
    events.push(TraceEvent::InstanceCompleted {
        instance: instance.id().clone(),
        outputs: outputs.clone(),
    });
    Ok(InstanceOutputs::new(instance.id().clone(), outputs))
}

fn bind_instance_inputs(
    instance: &CoreInstance,
    routed_outputs: &BTreeMap<(InstanceId, FieldName), RuntimeValue>,
    values: &mut BTreeMap<CoreValueId, RuntimeValue>,
    events: &[TraceEvent],
) -> Result<(), ExecutionFailure> {
    for input in instance.implementation_ir().inputs() {
        let binding = instance
            .input_bindings()
            .iter()
            .find(|binding| binding.input() == input.name())
            .ok_or_else(|| {
                fail(
                    RuntimeError::InvalidProgram {
                        message: format!(
                            "Core instance '{}.{}' has no input binding",
                            instance.id(),
                            input.name()
                        ),
                    },
                    events,
                )
            })?;
        let source_key = (
            binding.source_instance().clone(),
            binding.source_output().clone(),
        );
        let value = routed_outputs.get(&source_key).cloned().ok_or_else(|| {
            fail(
                RuntimeError::MissingInputValue {
                    instance: instance.id().clone(),
                    input: input.name().clone(),
                },
                events,
            )
        })?;
        values.insert(input.value(), value);
    }
    Ok(())
}

fn collect_instance_outputs(
    instance: &CoreInstance,
    values: &BTreeMap<CoreValueId, RuntimeValue>,
    routed_outputs: &mut BTreeMap<(InstanceId, FieldName), RuntimeValue>,
    events: &[TraceEvent],
) -> Result<Vec<(FieldName, RuntimeValue)>, ExecutionFailure> {
    let mut outputs = Vec::with_capacity(instance.implementation_ir().outputs().len());
    for output in instance.implementation_ir().outputs() {
        let value = values.get(&output.value()).cloned().ok_or_else(|| {
            fail(
                RuntimeError::MissingValue {
                    instance: instance.id().clone(),
                    value: output.value(),
                },
                events,
            )
        })?;
        if !value.matches_type(output.value_type()) {
            return Err(fail(
                RuntimeError::OperationTypeMismatch {
                    instance: instance.id().clone(),
                    value: output.value(),
                    expected: output.value_type().clone(),
                },
                events,
            ));
        }
        routed_outputs.insert(
            (instance.id().clone(), output.name().clone()),
            value.clone(),
        );
        outputs.push((output.name().clone(), value));
    }
    Ok(outputs)
}

fn execute_operation(
    state: &mut RuntimeState,
    instance: &CoreInstance,
    operation: &CoreOperation,
    values: &mut BTreeMap<CoreValueId, RuntimeValue>,
    host: &mut impl EffectHost,
    events: &mut Vec<TraceEvent>,
) -> Result<(), ExecutionFailure> {
    match operation {
        CoreOperation::Const {
            result,
            value_type,
            value,
        } => execute_const(instance, *result, value_type, value, values, events),
        CoreOperation::Identity { result, input } => {
            execute_identity(instance, *result, *input, values, events)
        }
        CoreOperation::AddI64 {
            result,
            left,
            right,
        } => execute_add_i64(instance, *result, *left, *right, values, events),
        CoreOperation::ConcatText {
            result,
            left,
            right,
        } => execute_concat_text(instance, *result, *left, *right, values, events),
        CoreOperation::ListPushBoundedDropOldest {
            result,
            list,
            item,
            capacity,
        } => execute_list_push_bounded_drop_oldest(
            instance, *result, *list, *item, *capacity, values, events,
        ),
        CoreOperation::StateRead {
            result,
            slot,
            value_type,
        } => execute_state_read(state, instance, *result, slot, value_type, values, events),
        CoreOperation::StateWrite { slot, value } => {
            execute_state_write(state, instance, slot, *value, values, events)
        }
        CoreOperation::EffectCall {
            effect,
            arguments,
            results,
        } => execute_effect_call(instance, effect, arguments, results, values, host, events),
    }
}

fn execute_const(
    instance: &CoreInstance,
    result: CoreValueId,
    value_type: &ValueType,
    value: &RuntimeValue,
    values: &mut BTreeMap<CoreValueId, RuntimeValue>,
    events: &[TraceEvent],
) -> Result<(), ExecutionFailure> {
    if !value.matches_type(value_type) {
        return Err(fail(
            RuntimeError::OperationTypeMismatch {
                instance: instance.id().clone(),
                value: result,
                expected: value_type.clone(),
            },
            events,
        ));
    }
    values.insert(result, value.clone());
    Ok(())
}

fn execute_identity(
    instance: &CoreInstance,
    result: CoreValueId,
    input: CoreValueId,
    values: &mut BTreeMap<CoreValueId, RuntimeValue>,
    events: &[TraceEvent],
) -> Result<(), ExecutionFailure> {
    let value = require_value(values, instance.id(), input, events)?.clone();
    values.insert(result, value);
    Ok(())
}

fn execute_add_i64(
    instance: &CoreInstance,
    result: CoreValueId,
    left: CoreValueId,
    right: CoreValueId,
    values: &mut BTreeMap<CoreValueId, RuntimeValue>,
    events: &[TraceEvent],
) -> Result<(), ExecutionFailure> {
    let left_number = require_i64(values, instance.id(), left, events)?;
    let right_number = require_i64(values, instance.id(), right, events)?;
    let sum = left_number.checked_add(right_number).ok_or_else(|| {
        fail(
            RuntimeError::ArithmeticOverflow {
                instance: instance.id().clone(),
            },
            events,
        )
    })?;
    values.insert(result, RuntimeValue::I64(sum));
    Ok(())
}

fn execute_concat_text(
    instance: &CoreInstance,
    result: CoreValueId,
    left: CoreValueId,
    right: CoreValueId,
    values: &mut BTreeMap<CoreValueId, RuntimeValue>,
    events: &[TraceEvent],
) -> Result<(), ExecutionFailure> {
    let left_value = require_text(values, instance.id(), left, events)?;
    let right_value = require_text(values, instance.id(), right, events)?;
    let mut joined = String::with_capacity(left_value.len() + right_value.len());
    joined.push_str(left_value);
    joined.push_str(right_value);
    values.insert(result, RuntimeValue::Text(joined));
    Ok(())
}

fn execute_list_push_bounded_drop_oldest(
    instance: &CoreInstance,
    result: CoreValueId,
    list: CoreValueId,
    item: CoreValueId,
    capacity: u16,
    values: &mut BTreeMap<CoreValueId, RuntimeValue>,
    events: &[TraceEvent],
) -> Result<(), ExecutionFailure> {
    if capacity == 0 {
        return Err(fail(
            RuntimeError::InvalidProgram {
                message: "bounded list capacity must be greater than zero".to_owned(),
            },
            events,
        ));
    }
    let list_value = require_value(values, instance.id(), list, events)?.clone();
    let RuntimeValue::List(mut queue) = list_value else {
        return Err(fail(
            RuntimeError::InvalidProgram {
                message: format!(
                    "instance '{}' bounded push input is not a list",
                    instance.id()
                ),
            },
            events,
        ));
    };
    let item = require_value(values, instance.id(), item, events)?.clone();
    let capacity = usize::from(capacity);
    if queue.len() >= capacity {
        let discard = queue.len() - capacity + 1;
        drop(queue.drain(0..discard));
    }
    queue.push(item);
    values.insert(result, RuntimeValue::List(queue));
    Ok(())
}

fn execute_state_read(
    state: &RuntimeState,
    instance: &CoreInstance,
    result: CoreValueId,
    slot: &FieldName,
    value_type: &ValueType,
    values: &mut BTreeMap<CoreValueId, RuntimeValue>,
    events: &mut Vec<TraceEvent>,
) -> Result<(), ExecutionFailure> {
    let key = StateCellKey::new(instance.id().clone(), slot.clone());
    let value = state.get(&key).cloned().ok_or_else(|| {
        fail(
            RuntimeError::MissingState {
                instance: instance.id().clone(),
                slot: slot.clone(),
            },
            events,
        )
    })?;
    if !value.matches_type(value_type) {
        return Err(fail(
            RuntimeError::StateTypeMismatch {
                instance: instance.id().clone(),
                slot: slot.clone(),
            },
            events,
        ));
    }
    events.push(TraceEvent::StateRead {
        instance: instance.id().clone(),
        slot: slot.clone(),
        value: value.clone(),
    });
    values.insert(result, value);
    Ok(())
}

fn execute_state_write(
    state: &mut RuntimeState,
    instance: &CoreInstance,
    slot: &FieldName,
    value: CoreValueId,
    values: &BTreeMap<CoreValueId, RuntimeValue>,
    events: &mut Vec<TraceEvent>,
) -> Result<(), ExecutionFailure> {
    let state_slot = instance.state_slot(slot).ok_or_else(|| {
        fail(
            RuntimeError::InvalidProgram {
                message: format!(
                    "Core instance '{}.{}' references an unknown state slot",
                    instance.id(),
                    slot
                ),
            },
            events,
        )
    })?;
    let written_value = require_value(values, instance.id(), value, events)?.clone();
    if !written_value.matches_type(state_slot.value_type()) {
        return Err(fail(
            RuntimeError::StateTypeMismatch {
                instance: instance.id().clone(),
                slot: slot.clone(),
            },
            events,
        ));
    }
    let key = StateCellKey::new(instance.id().clone(), slot.clone());
    let previous = state.insert(key, written_value.clone());
    events.push(TraceEvent::StateWrite {
        instance: instance.id().clone(),
        slot: slot.clone(),
        previous,
        value: written_value,
    });
    Ok(())
}

fn execute_effect_call(
    instance: &CoreInstance,
    effect: &EffectRef,
    arguments: &[CoreValueId],
    results: &[CoreEffectResult],
    values: &mut BTreeMap<CoreValueId, RuntimeValue>,
    host: &mut impl EffectHost,
    events: &mut Vec<TraceEvent>,
) -> Result<(), ExecutionFailure> {
    if !instance.effect_is_granted(effect) {
        return Err(fail(
            RuntimeError::EffectNotGranted {
                instance: instance.id().clone(),
                effect: effect.clone(),
            },
            events,
        ));
    }
    let argument_values = arguments
        .iter()
        .map(|value| require_value(values, instance.id(), *value, events).cloned())
        .collect::<Result<Vec<_>, _>>()?;
    let request = EffectRequest::new(
        instance.id().clone(),
        effect.clone(),
        argument_values.clone(),
    );
    let effect_outputs = host.invoke(&request).map_err(|error| {
        fail(
            RuntimeError::EffectHostFailed {
                instance: instance.id().clone(),
                effect: effect.clone(),
                message: error.to_string(),
            },
            events,
        )
    })?;
    validate_effect_outputs(instance, effect, results, &effect_outputs, values, events)?;
    events.push(TraceEvent::EffectCall {
        instance: instance.id().clone(),
        effect: effect.clone(),
        arguments: argument_values,
        results: effect_outputs,
    });
    Ok(())
}

fn validate_effect_outputs(
    instance: &CoreInstance,
    effect: &EffectRef,
    results: &[CoreEffectResult],
    effect_outputs: &[RuntimeValue],
    values: &mut BTreeMap<CoreValueId, RuntimeValue>,
    events: &[TraceEvent],
) -> Result<(), ExecutionFailure> {
    if effect_outputs.len() != results.len() {
        return Err(fail(
            RuntimeError::EffectResultCountMismatch {
                instance: instance.id().clone(),
                effect: effect.clone(),
            },
            events,
        ));
    }
    for (index, (result, output_value)) in results.iter().zip(effect_outputs).enumerate() {
        if !output_value.matches_type(result.value_type()) {
            return Err(fail(
                RuntimeError::EffectResultTypeMismatch {
                    instance: instance.id().clone(),
                    effect: effect.clone(),
                    index,
                },
                events,
            ));
        }
        values.insert(result.value(), output_value.clone());
    }
    Ok(())
}

fn require_value<'a>(
    values: &'a BTreeMap<CoreValueId, RuntimeValue>,
    instance: &InstanceId,
    value: CoreValueId,
    events: &[TraceEvent],
) -> Result<&'a RuntimeValue, ExecutionFailure> {
    values.get(&value).ok_or_else(|| {
        fail(
            RuntimeError::MissingValue {
                instance: instance.clone(),
                value,
            },
            events,
        )
    })
}

fn require_i64(
    values: &BTreeMap<CoreValueId, RuntimeValue>,
    instance: &InstanceId,
    value: CoreValueId,
    events: &[TraceEvent],
) -> Result<i64, ExecutionFailure> {
    match require_value(values, instance, value, events)? {
        RuntimeValue::I64(number) => Ok(*number),
        _ => Err(fail(
            RuntimeError::OperationTypeMismatch {
                instance: instance.clone(),
                value,
                expected: ValueType::I64,
            },
            events,
        )),
    }
}

fn require_text<'a>(
    values: &'a BTreeMap<CoreValueId, RuntimeValue>,
    instance: &InstanceId,
    value: CoreValueId,
    events: &[TraceEvent],
) -> Result<&'a str, ExecutionFailure> {
    match require_value(values, instance, value, events)? {
        RuntimeValue::Text(text) => Ok(text),
        _ => Err(fail(
            RuntimeError::OperationTypeMismatch {
                instance: instance.clone(),
                value,
                expected: ValueType::Text,
            },
            events,
        )),
    }
}

fn check_cancelled(
    cancellation: &CancellationToken,
    events: &mut Vec<TraceEvent>,
) -> Result<(), ExecutionFailure> {
    if cancellation.is_cancelled() {
        events.push(TraceEvent::Cancelled);
        Err(fail(RuntimeError::Cancelled, events))
    } else {
        Ok(())
    }
}

fn fail(error: RuntimeError, events: &[TraceEvent]) -> ExecutionFailure {
    ExecutionFailure {
        error,
        trace: ExecutionTrace::new(events.to_vec()),
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct RecordedEffect {
    request: EffectRequest,
    results: Vec<RuntimeValue>,
}

/// Effect host that replays exact effect receipts from a prior execution trace.
#[derive(Clone, Debug)]
pub struct ReplayEffectHost {
    effects: Vec<RecordedEffect>,
    next: usize,
}

impl ReplayEffectHost {
    #[must_use]
    pub fn from_trace(trace: &ExecutionTrace) -> Self {
        let effects = trace
            .events()
            .iter()
            .filter_map(|event| match event {
                TraceEvent::EffectCall {
                    instance,
                    effect,
                    arguments,
                    results,
                } => Some(RecordedEffect {
                    request: EffectRequest::new(
                        instance.clone(),
                        effect.clone(),
                        arguments.clone(),
                    ),
                    results: results.clone(),
                }),
                _ => None,
            })
            .collect();
        Self { effects, next: 0 }
    }

    #[must_use]
    pub fn is_exhausted(&self) -> bool {
        self.next == self.effects.len()
    }
}

impl EffectHost for ReplayEffectHost {
    fn invoke(&mut self, request: &EffectRequest) -> Result<Vec<RuntimeValue>, EffectHostError> {
        let Some(expected) = self.effects.get(self.next) else {
            return Err(EffectHostError::new(
                "replay requested an effect beyond recorded trace",
            ));
        };
        if &expected.request != request {
            return Err(EffectHostError::new(format!(
                "replay effect mismatch: expected {:?}, got {:?}",
                expected.request, request
            )));
        }
        self.next += 1;
        Ok(expected.results.clone())
    }
}
