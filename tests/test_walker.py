import pytest

from avulto import DME, SourceLoc
from avulto.ast import Node


def test_walker_base(parsed_dme: DME):
    class VarAndReturnWalker:
        def visit_Return(self, node: Node.Return, source_loc: SourceLoc):
            assert str(source_loc.file_path) == "testenv.dm"
            assert source_loc.line == 36
            assert source_loc.column == 2

        def visit_Call(self, node: Node.Call, source_loc: SourceLoc):
            pass

        def visit_Identifier(self, node: Node.Identifier, source_loc: SourceLoc):
            pass

    varw = VarAndReturnWalker()
    parsed_dme.types["/obj/test_object"].procs["var_and_return"][0].walk(varw)


def test_visit_call(parsed_dme: DME):
    class CallWalker:
        def __init__(self):
            self.calls: list[Node.Call] = list()

        def visit_Call(self, node: Node.Call, source_loc: SourceLoc):
            self.calls.append(node)

    walker = CallWalker()
    parsed_dme.types["/obj/test_object"].procs["test_visit_call"][0].walk(walker)
    assert len(walker.calls) == 2
    assert all(isinstance(call, Node.Call) for call in walker.calls)


def test_bad_walker(parsed_dme: DME):
    class BadWalker:
        def __getattr__(self, name):
            raise RuntimeError("ouch")

    walker = BadWalker()
    with pytest.raises(RuntimeError):
        parsed_dme.types["/obj/test_object"].procs["test_visit_call"][0].walk(walker)


def test_proc_find_nested_calls(parsed_dme: DME):
    proc = parsed_dme.types["/obj/test_object"].procs["test_visit_call"][0]
    calls = list(proc.find(Node.Call))
    assert len(calls) == 3
    assert [str(call.name) for call in calls] == [
        "example_call",
        "example_call",
        "var_anr_return",
    ]


def test_proc_find_nested_input_and_call(parsed_dme: DME):
    proc = parsed_dme.types["/obj/test_object"].procs["test_nested_input"][0]
    found = list(proc.find(Node.Input, Node.Call))
    assert [type(n) for n in found] == [
        Node.Call,
        Node.Input,
        Node.Call,
        Node.Call,
    ]
    assert str(found[0].name) == "text2num"
    assert str(found[2].name) == "sanitize"
    assert str(found[3].name) == "tgui_input_text"


def test_proc_find_all_and_invalid_type(parsed_dme: DME):
    proc = parsed_dme.types["/obj/test_object"].procs["test_visit_call"][0]
    all_nodes = list(proc.find())
    assert len(all_nodes) > 3
    assert all(isinstance(n, Node) for n in all_nodes)

    with pytest.raises(TypeError):
        proc.find(int)


def test_node_children_and_find(parsed_dme: DME):
    proc = parsed_dme.types["/obj/test_object"].procs["test_nested_input"][0]
    returns = list(proc.find(Node.Return))
    assert len(returns) == 1
    ret = returns[0]
    assert len(ret.children()) == 1
    nested_calls = list(ret.find(Node.Call))
    assert [str(c.name) for c in nested_calls] == ["sanitize", "tgui_input_text"]


def test_proc_path(parsed_dme: DME):
    root_proc = parsed_dme.types["/"].procs["hell_yeah"][0]
    assert root_proc.path == "/proc/hell_yeah"
    assert repr(root_proc) == "<Proc /proc/hell_yeah>"

    obj_proc = parsed_dme.types["/obj/foo"].procs["proc1"][0]
    assert obj_proc.path == "/obj/foo/proc/proc1"
    assert repr(obj_proc) == "<Proc /obj/foo/proc/proc1>"
