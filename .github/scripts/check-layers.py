"""Check that the modules keep to their layers.

The diagram in the section "Modules" of docs/explanation/architecture.md names
the layers and the modules of each one. The script follows the `mod`
declarations from src/lib.rs and checks these rules:

- The table below the diagram has the same modules as the diagram, and lib.rs
  declares no others. lib.rs can lack a module that isn't written yet.
- A module uses its own layer and the layers below it, never one above.
- No two modules use each other, directly or through further modules.
- The layers below the top use no outside crate that isn't in LOWER, and no
  module of tokio or the standard library that reaches the network.

A use is any path from the crate root, from a parent module or from an outside
crate, in a `use` declaration or in an expression. Cargo.toml names the outside
crates. Tests and imports for doc comments don't count.

Usage, at the top of the repository: python3 -I .github/scripts/check-layers.py
"""

import os
import re
import sys
import tomllib

SOURCES = "src"
DOCUMENT = "docs/explanation/architecture.md"
SECTION = "## Modules"
LAYER = re.compile(r'subgraph (\w+)\["([^"]+)"\]')
MODULE = re.compile(r'\w+\["(\w+)"\]')
ARROW = re.compile(r"(\w+) --> (\w+)")
ROW = re.compile(r"\| `(\w+)` \|")
# How a path begins: in the program itself, or in the standard library.
INSIDE = {"crate", "self", "super"}
STANDARD = {"std", "core", "alloc"}
# The outside crates that every layer can use.
LOWER = {"assaytrum", "tokio"}
# The modules of these crates that reach the network, and the types in them
# that only hold an address.
NETWORK = [
    ["tokio", "net"],
    ["std", "net"],
    ["std", "os", "unix", "net"],
    ["std", "os", "linux", "net"],
]
ADDRESSES = {
    "AddrParseError", "IpAddr", "Ipv4Addr", "Ipv6Addr", "SocketAddr", "SocketAddrV4",
    "SocketAddrV6",
}
TOKEN = re.compile(
    r"""//[^\n]*
    | (?:b|c)?r(?P<hashes>\#*)".*?"(?P=hashes)
    | (?:b|c)?"(?:[^"\\]|\\.)*"
    | b?'(?:[^'\\\n]|\\[^\n]*?)'
    | '\w+
    | (?:r\#)?\w+
    | ::
    | \S""",
    re.VERBOSE | re.DOTALL,
)
LITERAL = re.compile(r"""//|(?:b|c)?r?\#*"|b?'""")
NAME = re.compile(r"(?:r#)?\w+")
OPEN = {"(": ")", "[": "]", "{": "}"}
ITEMS = {
    "async", "const", "enum", "extern", "fn", "impl", "macro_rules", "mod", "pub", "static",
    "struct", "trait", "type", "union", "unsafe", "use",
}


def tokens_of(path):
    """Gives the tokens of a Rust file with their lines, without comments and
    literals."""
    with open(path, encoding="utf-8") as file:
        text = file.read()
    tokens = []
    position = 0
    line = 1
    while position < len(text):
        if text.startswith("/*", position):
            end = comment_end(text, position)
        else:
            match = TOKEN.match(text, position)
            if match is None:
                end = position + 1
            else:
                end = match.end()
                if LITERAL.match(match.group()) is None:
                    tokens.append((match.group(), line))
        line += text.count("\n", position, end)
        position = end
    return tokens


def comment_end(text, position):
    """Gives the position after the block comment that begins at `position`."""
    depth = 0
    while position < len(text):
        if text.startswith("/*", position):
            depth += 1
            position += 2
        elif text.startswith("*/", position):
            depth -= 1
            position += 2
            if depth == 0:
                return position
        else:
            position += 1
    return position


def word(tokens, index):
    """Gives the token at `index`, or an empty text outside the file."""
    if 0 <= index < len(tokens):
        return tokens[index][0]
    return ""


def group_end(tokens, index):
    """Gives the index after the bracket that closes the one at `index`."""
    depth = 0
    while index < len(tokens):
        if word(tokens, index) in OPEN:
            depth += 1
        elif word(tokens, index) in OPEN.values():
            depth -= 1
            if depth == 0:
                return index + 1
        index += 1
    return index


def item_end(tokens, index):
    """Gives the index after the item, field or statement at `index`."""
    while word(tokens, index) == "#":
        index = group_end(tokens, index + 1)
    is_item = word(tokens, index) in ITEMS
    while index < len(tokens):
        token = word(tokens, index)
        if token in OPEN.values():
            return index
        if token == ";" or (token == "," and not is_item):
            return index + 1
        if token in OPEN:
            index = group_end(tokens, index)
            if token == "{" and word(tokens, index) not in {";", ","}:
                return index
        else:
            index += 1
    return index


def is_left_out(tokens, index):
    """Tells whether the attribute at `index` keeps its item for tests or for
    rustdoc."""
    end = group_end(tokens, index + 1)
    condition = "".join([token for token, _ in tokens[index + 2:end - 1]])
    return condition in {"cfg(test)", "cfg(doc)"} or condition.startswith("cfg(all(test,")


def read_path(tokens, index, path):
    """Adds the names of the path at `index` to `path`. Gives the index after
    them, at a `{`, at a `*`, or after the last name."""
    while NAME.fullmatch(word(tokens, index)) is not None:
        path.append(word(tokens, index).removeprefix("r#"))
        index += 1
        if word(tokens, index) != "::":
            break
        index += 1
    return index


def read_tree(tokens, index, start, found):
    """Adds the paths of the use tree at `index` to `found`. Gives the index
    after it. A path ends with `*` when the code can reach everything below it
    under a name that the script doesn't follow."""
    path = list(start)
    line = tokens[index][1]
    if word(tokens, index) == "::":
        index += 1
    index = read_path(tokens, index, path)
    if word(tokens, index) == "{":
        index += 1
        while word(tokens, index) not in {"}", ""}:
            # A `$name` of a macro gives no path, and the loop still has to end.
            index = max(read_tree(tokens, index, path, found), index + 1)
            if word(tokens, index) == ",":
                index += 1
        return index + 1
    if word(tokens, index) == "*":
        path.append("*")
        index += 1
    elif word(tokens, index) == "as":
        path.append("*")
        index += 2
    found.append((path, line))
    return index


def absolute(path, module):
    """Turns a path that starts with `crate`, `self` or `super` into one from
    the crate root."""
    if path[0] == "crate":
        return path[1:]
    base = list(module)
    rest = list(path)
    while len(rest) > 0 and rest[0] in {"self", "super"}:
        if rest[0] == "super" and len(base) > 0:
            base.pop()
        rest.pop(0)
    return base + rest


def read_uses(tokens, index, roots, found):
    """Adds the paths that the `use` declaration or the path at `index` uses to
    `found`. Gives the index after them, or `index` if there are none."""
    token, after = word(tokens, index), word(tokens, index + 1)
    if token == "use" and after != "<":
        return read_tree(tokens, index + 1, [], found)
    if token == "extern" and after == "crate":
        return read_tree(tokens, index + 2, [], found)
    if after == "::" and token in roots:
        path = []
        end = read_path(tokens, index, path)
        found.append((path, tokens[index][1]))
        return end
    return index


def read_module(path, module, roots, uses, children):
    """Collects the paths that a file uses, each with the file, the line and
    the module, and the modules that the file declares."""
    tokens = tokens_of(path)
    inline = []
    depth = 0
    index = 0
    while index < len(tokens):
        token = word(tokens, index)
        here = module + [name for name, _ in inline]
        if token == "#" and word(tokens, index + 1) == "[":
            if is_left_out(tokens, index):
                index = item_end(tokens, index)
            else:
                index = group_end(tokens, index + 1)
            continue
        if token == "mod" and word(tokens, index + 2) == ";":
            children.append(here + [word(tokens, index + 1)])
            index += 3
            continue
        if token == "mod" and word(tokens, index + 2) == "{":
            inline.append((word(tokens, index + 1), depth))
            index += 2
            continue
        found = []
        end = read_uses(tokens, index, roots, found)
        for used, line in found:
            if len(used) > 0 and used[0] in roots:
                target = absolute(used, here) if used[0] in INSIDE else None
                uses.append((path, line, here, used, target))
        if end > index:
            index = end
            continue
        if token == "{":
            depth += 1
        elif token == "}":
            depth -= 1
            if len(inline) > 0 and inline[-1][1] == depth:
                inline.pop()
        index += 1


def read_crate():
    """Gives every use in the crate, and the modules that lib.rs declares."""
    with open("Cargo.toml", "rb") as file:
        dependencies = tomllib.load(file)["dependencies"]
    roots = INSIDE | STANDARD
    for name in dependencies:
        roots.add(name.replace("-", "_"))
    uses = []
    children = []
    read_module(os.path.join(SOURCES, "lib.rs"), [], roots, uses, children)
    declared = [module[0] for module in children]
    while len(children) > 0:
        module = children.pop()
        read_module(os.path.join(SOURCES, *module) + ".rs", module, roots, uses, children)
    return uses, declared


def read_document():
    """Gives the layer of each module, the layers below each layer, the text of
    each layer, and the modules of the table."""
    layers = {}
    arrows = {}
    texts = {}
    rows = []
    layer = None
    inside = False
    with open(DOCUMENT, encoding="utf-8") as file:
        for line in file:
            if line.startswith("## "):
                inside = line.strip() == SECTION
            if not inside:
                continue
            begin, module = LAYER.search(line), MODULE.search(line)
            arrow, row = ARROW.search(line), ROW.match(line)
            if begin is not None:
                layer = begin.group(1)
                texts[layer] = begin.group(2)
            elif line.strip() == "end":
                layer = None
            elif module is not None and layer is not None:
                layers[module.group(1)] = layer
            elif arrow is not None:
                arrows.setdefault(arrow.group(1), []).append(arrow.group(2))
            elif row is not None:
                rows.append(row.group(1))
    return layers, arrows, texts, rows


def reached(start, arrows):
    """Gives everything that the arrows lead to from `start`."""
    found = set()
    left = [start]
    while len(left) > 0:
        for target in arrows.get(left.pop(), []):
            if target not in found:
                found.add(target)
                left.append(target)
    return found


def document_problems(layers, rows, declared):
    """Gives the differences between the diagram, the table and lib.rs."""
    problems = []
    if len(layers) == 0:
        problems.append(DOCUMENT + ": the diagram of the modules is missing")
    for module in sorted(set(layers) ^ set(rows)):
        problems.append(DOCUMENT + ": `" + module + "` is in the diagram or in the table alone")
    for module in declared:
        if module not in layers:
            problems.append(DOCUMENT + ": `" + module + "` of lib.rs isn't in the diagram")
    return problems


def outside_problem(used):
    """Gives the rule for the layers below the top that the use of an outside
    crate breaks, if any."""
    if used[0] not in STANDARD | LOWER:
        return "an outside crate for the layer at the top"
    names = [name for name in used if name not in {"self", "*"}]
    for path in NETWORK:
        if len(names) > len(path) and names[:len(path)] == path:
            if names[len(path)] in ADDRESSES:
                return None
            return "the network, which is for the layer at the top"
        hidden = len(names) > 1 or used[-1] == "*"
        if hidden and names == path[:len(names)]:
            return "a module that reaches the network, so the next names stay unseen"
    return None


def problem_of(module, used, target, layers, arrows, texts):
    """Gives the rule that a use breaks, if any."""
    layer = layers[module]
    text = "`" + module + "` (" + texts[layer] + ") uses `" + "::".join(used) + "`"
    if target is None:
        below = set()
        for name in texts:
            below |= reached(name, arrows)
        problem = outside_problem(used) if layer in below else None
        return None if problem is None else text + ", " + problem
    if len(target) == 0 or target[0] not in layers:
        return text + ", which is no module of the diagram"
    other = layers[target[0]]
    if other != layer and other not in reached(layer, arrows):
        return text + ", a layer above (" + texts[other] + ")"
    return None


def main(arguments):
    if len(arguments) != 0:
        print(__doc__, file=sys.stderr)
        return 2

    layers, arrows, texts, rows = read_document()
    uses, declared = read_crate()
    problems = document_problems(layers, rows, declared)
    if len(problems) > 0:
        print("\n".join(problems))
        return 1

    graph = {}
    checked = 0
    for path, line, here, used, target in uses:
        if len(here) == 0 or (target is not None and target[:1] == here[:1]):
            continue
        checked += 1
        problem = problem_of(here[0], used, target, layers, arrows, texts)
        if problem is not None:
            problems.append(path + ":" + str(line) + ": " + problem)
        elif target is not None:
            graph.setdefault(here[0], []).append(target[0])
    for module in sorted(graph):
        if module in reached(module, graph):
            problems.append("`" + module + "` and the modules that it uses depend on each other")
    for problem in problems:
        print(problem)
    print("modules: " + str(len(declared)) + ", uses checked: " + str(checked)
          + ", problems: " + str(len(problems)))
    return 0 if len(problems) == 0 else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
