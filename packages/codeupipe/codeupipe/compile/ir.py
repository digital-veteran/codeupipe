# Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
"""
Pipeline IR — the shared intermediate representation for converter v2.

Both directions (CUP -> plain-Python, plain-Python -> CUP) read and write
this same IR. Keeping it as the single source of truth is what makes the
round-trip contract enforceable.

Design notes:
    * ``call_ast`` is an ``ast.FunctionDef`` — NOT a source string. Emitters
      use ``ast.unparse`` when they need text. This eliminates whole classes
      of formatting-drift bugs.
    * The IR is intentionally small. Any concept not captured here is
      out of scope.
    * Frozen dataclasses — the IR is data, not state. Rewriters produce new
      IR nodes rather than mutating in place.
"""

from __future__ import annotations

import ast
from dataclasses import dataclass, field
from typing import Any, Dict, List, Literal, Optional


__all__ = [
    "StepKind",
    "SourceHint",
    "Pattern",
    "ContractPrimitive",
    "DataFlowEventKind",
    "PipelineMeta",
    "ConditionIR",
    "PrimitiveContractIR",
    "DataFlowEventIR",
    "SymbolFlowShapeIR",
    "StepIR",
    "HookIR",
    "PipelineIR",
]


StepKind = Literal["filter", "valve", "tap", "check"]
ContractPrimitive = Literal["payload", "filter", "valve", "tap", "hook", "pipeline", "state", "unknown"]
DataFlowEventKind = Literal["set", "read"]
SourceHint = Literal["cup", "standard"]
Pattern = Literal["flat", "mvc", "clean", "hexagonal"]


@dataclass(frozen=True)
class PipelineMeta:
    """Provenance and target-layout hints carried alongside the IR."""

    pattern: Pattern = "flat"
    source_hint: SourceHint = "cup"


@dataclass(frozen=True)
class PrimitiveContractIR:
    """Language-agnostic primitive assignment for a discovered symbol."""

    module_ref: str
    symbol: str
    symbol_kind: Literal["function", "class"]
    primitive: ContractPrimitive
    confidence: float = 0.0
    reasons: List[str] = field(default_factory=list)


@dataclass(frozen=True)
class DataFlowEventIR:
    """Abstract data-flow event observed within a symbol body."""

    module_ref: str
    symbol: str
    event: DataFlowEventKind
    key: str
    index: int
    conditional: bool = False


@dataclass(frozen=True)
class SymbolFlowShapeIR:
    """Per-symbol abstract shape summary for set/read contracts."""

    module_ref: str
    symbol: str
    keys_set: List[str] = field(default_factory=list)
    keys_read: List[str] = field(default_factory=list)
    keys_reassigned: List[str] = field(default_factory=list)
    conditionally_set_keys: List[str] = field(default_factory=list)
    reads_before_any_set: List[str] = field(default_factory=list)
    reads_before_unconditional_set: List[str] = field(default_factory=list)


@dataclass(frozen=True)
class ConditionIR:  # cup: allow-plain a record of data: it can write its test for another name
    """One condition of a step contract, as plain Python.

    Attributes:
        label: The step that has it, as the error names it.
        side: ``"requires"`` | ``"ensures"``.
        name: The condition, as the error names it.
        test: An expression on the dict ``data``.
        ident: The module and the function of a Predicate of your own. Empty
            for a KeyPredicate, whose test is only the expression.
        source: The text of that module.
    """

    label: str
    side: str
    name: str
    test: str
    ident: str = ""
    source: str = ""

    def on(self, variable: str) -> str:
        """The test on a dict that has another name (a nested pipeline works on its own)."""
        tree = ast.parse(self.test, mode="eval")
        for node in ast.walk(tree):
            if isinstance(node, ast.Name) and node.id == "data":
                node.id = variable
        return ast.unparse(tree)


@dataclass(frozen=True)
class StepIR:  # cup: allow-plain a record of data: it checks its own fields when it is made
    """A single pipeline step in canonical form.

    Attributes:
        name: The step's name as it appears in ``Pipeline.add_filter(name=...)``.
        kind: ``"filter"`` | ``"valve"`` | ``"tap"`` | ``"check"``. A check runs
            no step: it is one side of the contract of a Pipeline, before
            its first step or after its last.
        requires: The conditions to ask before the step (ConditionIR).
        ensures: The conditions to ask after it.
        call_ast: The rewritten body as an ``ast.FunctionDef`` whose parameter
            is named ``data`` (never ``payload``). This is the canonical shape
            emitters lower to plain Python.
        predicate_ast: Only populated when ``kind == "valve"``. Lambda or
            FunctionDef whose parameter is ``data``.
        docstring: The original ``call`` method docstring, preserved for
            downstream emitters.
        source_hint: The original class or function name (for diagnostics
            and for emitters that want to preserve names).
        imports: Import lines the step needs, sorted.
        definitions: Top-level statements copied from the step's defining
            module (constants, helpers, classes), in source order, so the
            emitted file runs without that module.
        ident: The Python identifier the generated code uses for this step's
            module and function (``step_03_validate``). Generated, never taken
            from ``name``: ``name`` is the step's label (such as
            ``Validate#2``), which is not an identifier.
        group: For a step flattened out of a nested Pipeline, the name of the
            top-level step that nested it (``inner`` for ``inner__greet``).
            Observable export uses it to report the nested pipeline as one
            step, as the dynamic run does. ``None`` for top-level steps.
        test_spec: Structured testing hints gathered during detection. This is
            deliberately lightweight dict data so generators can deepen test
            quality without re-parsing emitted code.
    """

    name: str
    kind: StepKind
    call_ast: ast.FunctionDef
    predicate_ast: Optional[ast.AST] = None
    docstring: Optional[str] = None
    source_hint: Optional[str] = None
    imports: tuple = ()
    definitions: tuple = ()
    test_spec: Dict[str, Any] = field(default_factory=dict)
    group: Optional[str] = None
    ident: str = ""
    requires: tuple = ()
    ensures: tuple = ()

    @property
    def is_async(self) -> bool:
        """The step's ``call`` (or ``observe``, for a Tap) is a coroutine."""
        return isinstance(self.call_ast, ast.AsyncFunctionDef)

    @property
    def predicate_is_async(self) -> bool:
        """A Valve's predicate ``test`` is a coroutine."""
        return isinstance(self.predicate_ast, ast.AsyncFunctionDef)

    def __post_init__(self):
        # IR built by hand (tests, the import direction) names steps with
        # identifiers already; default ``ident`` to that name.
        if not self.ident:
            object.__setattr__(self, "ident", self.name)


@dataclass(frozen=True)
class HookIR:
    """A pipeline-wide lifecycle hook in canonical form.

    The fast export refuses Hooks; the observable export lowers them.
    """

    name: str
    before_ast: Optional[ast.FunctionDef] = None
    after_ast: Optional[ast.FunctionDef] = None
    on_error_ast: Optional[ast.FunctionDef] = None


@dataclass(frozen=True)
class PipelineIR:
    """The full canonical representation of a pipeline.

    ``async_hooks``: a Hook of the live pipeline has a coroutine method. The
    Hooks themselves are passed to ``run`` at run time, so only the source
    says whether they are async.
    """

    steps: List[StepIR] = field(default_factory=list)
    hooks: List[HookIR] = field(default_factory=list)
    meta: PipelineMeta = field(default_factory=PipelineMeta)
    test_spec: Dict[str, Any] = field(default_factory=dict)
    async_hooks: bool = False

    @property
    def is_async(self) -> bool:
        """The compiled ``run`` is a coroutine: some step or Hook is async."""
        return self.async_hooks or any(step.is_async or step.predicate_is_async for step in self.steps)
