"""Verify the shipped native signatures against the Python declarations."""

import ast
import inspect
from pathlib import Path

import pytatui
import pytest
from pytatui import Terminal
from pytatui import _pytatui as native


@pytest.fixture(scope="module")
def module():
    path = Path(__file__).resolve().parents[2] / "python/pytatui/_pytatui.pyi"
    return ast.parse(path.read_text(encoding="utf-8"))


def _declared_names(nodes):
    names = set()
    for node in nodes:
        if isinstance(node, (ast.ClassDef, ast.FunctionDef)):
            names.add(node.name)
        elif isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name):
            names.add(node.target.id)
        elif isinstance(node, ast.Assign):
            names.update(target.id for target in node.targets if isinstance(target, ast.Name))
    return {name for name in names if not name.startswith("_")}


def _stub_parameters(arguments):
    positional = arguments.posonlyargs + arguments.args
    required = len(positional) - len(arguments.defaults)
    result = []
    for index, arg in enumerate(positional):
        kind = (
            inspect.Parameter.POSITIONAL_ONLY
            if index < len(arguments.posonlyargs)
            else inspect.Parameter.POSITIONAL_OR_KEYWORD
        )
        if arg.arg != "self":
            result.append((arg.arg, kind, index < required))
    if arguments.vararg:
        result.append((arguments.vararg.arg, inspect.Parameter.VAR_POSITIONAL, False))
    for arg, default in zip(arguments.kwonlyargs, arguments.kw_defaults, strict=True):
        result.append((arg.arg, inspect.Parameter.KEYWORD_ONLY, default is None))
    if arguments.kwarg:
        result.append((arguments.kwarg.arg, inspect.Parameter.VAR_KEYWORD, False))
    return result


def _runtime_parameters(callable_object):
    result = []
    for parameter in inspect.signature(callable_object).parameters.values():
        if parameter.name == "self":
            continue
        required = (
            parameter.kind not in (inspect.Parameter.VAR_POSITIONAL, inspect.Parameter.VAR_KEYWORD)
            and parameter.default is inspect.Parameter.empty
        )
        result.append((parameter.name, parameter.kind, required))
    return result


def _literal_defaults(arguments):
    positional = arguments.posonlyargs + arguments.args
    pairs = zip(positional[len(positional) - len(arguments.defaults) :], arguments.defaults, strict=True)
    pairs = list(pairs) + list(zip(arguments.kwonlyargs, arguments.kw_defaults, strict=True))
    return {
        arg.arg: value.value
        for arg, value in pairs
        if isinstance(value, ast.Constant) and value.value is not Ellipsis
    }


def _has_multiple_signatures(function):
    return any(
        isinstance(decorator, ast.Attribute)
        or isinstance(decorator, ast.Name) and decorator.id in {"overload", "property"}
        for decorator in function.decorator_list
    )


def test_stub_exports_match_native_module(module):
    expected = {name for name in native.__all__ if not name.startswith("_")}
    assert _declared_names(module.body) == expected


def test_package_exports_are_present_and_include_native_api():
    exported = pytatui.__all__
    assert len(exported) == len(set(exported))
    assert set(native.__all__).issubset(exported)
    assert all(hasattr(pytatui, name) for name in exported)


def test_stub_classes_match_native_members(module):
    for cls in (node for node in module.body if isinstance(node, ast.ClassDef)):
        if cls.name.startswith("_"):
            continue
        runtime = getattr(native, cls.name)
        members = {name for name in vars(runtime) if not name.startswith("_")}
        assert _declared_names(cls.body) == members, cls.name


def test_public_native_signatures_match_stubs(module):
    checked = 0
    classes = [node for node in module.body if isinstance(node, ast.ClassDef)]
    for cls in classes:
        if cls.name.startswith("_"):
            continue
        runtime = getattr(native, cls.name)
        for function in (node for node in cls.body if isinstance(node, ast.FunctionDef)):
            if function.name.startswith("_") and function.name != "__init__":
                continue
            if _has_multiple_signatures(function):
                continue
            actual = runtime if function.name == "__init__" else getattr(runtime, function.name)
            if not callable(actual):
                continue
            try:
                parameters = _runtime_parameters(actual)
            except (TypeError, ValueError):
                continue
            assert _stub_parameters(function.args) == parameters, f"{cls.name}.{function.name}"
            signature = inspect.signature(actual)
            for name, value in _literal_defaults(function.args).items():
                assert signature.parameters[name].default == value, f"{cls.name}.{function.name}.{name}"
            checked += 1
    for function in (node for node in module.body if isinstance(node, ast.FunctionDef)):
        if function.name.startswith("_") or _has_multiple_signatures(function):
            continue
        actual = getattr(native, function.name)
        try:
            parameters = _runtime_parameters(actual)
        except (TypeError, ValueError):
            continue
        assert _stub_parameters(function.args) == parameters, function.name
        signature = inspect.signature(actual)
        for name, value in _literal_defaults(function.args).items():
            assert signature.parameters[name].default == value, f"{function.name}.{name}"
        checked += 1
    assert checked > 900, "native signature metadata unexpectedly unavailable"


def test_terminal_exit_stub_matches_runtime(module):
    terminal = next(
        node for node in module.body if isinstance(node, ast.ClassDef) and node.name == "Terminal"
    )
    method = next(
        node
        for node in terminal.body
        if isinstance(node, ast.FunctionDef) and node.name == "__exit__"
    )
    names = [arg.arg for arg in method.args.posonlyargs + method.args.args]
    assert names == list(inspect.signature(Terminal.__exit__).parameters)
    assert method.args.vararg is None


def test_installed_wheel_includes_current_stub():
    source = Path(__file__).resolve().parents[2] / "python/pytatui/_pytatui.pyi"
    installed = Path(pytatui.__file__).with_name("_pytatui.pyi")
    assert installed.with_name("py.typed").is_file()
    assert installed.read_text(encoding="utf-8") == source.read_text(encoding="utf-8")
