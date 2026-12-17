import tree_sitter as ts, tree_sitter_rust as rust
from pathlib import Path
import json, sys, re

parser = ts.Parser(ts.Language(rust.language()))
res = []


def walk(n, path, owner=None):
    if n.type == "function_item":
        name = n.child_by_field_name("name").text.decode()
        owner = [str(path), name, n.start_point[0] + 1, n.end_point[0] + 1, {}]
        res.append(owner)
    if owner and n.type in {
        "while_expression",
        "for_expression",
        "loop_expression",
        "closure_expression",
        "match_expression",
        "macro_invocation",
        "call_expression",
        "unsafe_block",
        "if_expression",
        "async_block",
    }:
        kind = n.type.split("_")[0]
        if kind == "call":
            fun = (
                n.child_by_field_name("function")
                .text.decode()
                .split(".")[-1]
                .split("::")[-1]
            )
            if fun.isidentifier():
                kind = fun
        if kind == "macro":
            kind = n.child_by_field_name("macro").text.decode() + "!"
        owner[4].setdefault(kind, []).append(n.start_point[0] + 1)
    for c in n.named_children:
        walk(c, path, owner)


for p in sorted([*Path("crates").rglob("*.rs"), *Path("tools").rglob("*.rs")]):
    t = parser.parse(p.read_bytes())
    assert not t.root_node.has_error, p
    walk(t.root_node, p)
json.dump(res, open(sys.argv[1], "w"))
