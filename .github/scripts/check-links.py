"""Check the links and the IDs in the files of the repository.

- A relative link in a Markdown document must name a file that exists, and its
  anchor, if any, must name a heading of that file as GitHub renders it. Other
  links are not checked.
- Each requirement, threat and scenario has one row that defines it, in
  docs/reference/requirements.md, in docs/reference/threat-model.md or in a file
  of docs/testing.
- An ID of one of them that a document, a source file or a settings file names
  must be defined. A name that begins with the prefix of none of them is not an
  ID.
- A link whose text has the ID of a requirement must lead to the section that
  defines it.
- The name of each test must begin with the ID of a scenario that a file of
  docs/testing defines, such as entry_001_joins_the_three_parts.

Usage, at the top of the repository: python3 -I .github/scripts/check-links.py
"""

import os
import re
import sys

REQUIREMENTS = os.path.join("docs", "reference", "requirements.md")
THREATS = os.path.join("docs", "reference", "threat-model.md")
SCENARIOS = os.path.join("docs", "testing")
LINK = re.compile(r"(?<!!)\[([^\]]*)\]\(([^)\s]+)\)")
HEADING = re.compile(r"#{1,6} (.*)")
ID = re.compile(r"\b([A-Z]{3,})-(\d{3})\b")
DEFINITION = re.compile(r"\| ([A-Z]{3,}-\d{3}) \|")
TEST_ATTRIBUTE = re.compile(r"\s*#\[(?:\w+::)*test\b")
FUNCTION = re.compile(r"\bfn (\w+)")
TEST_NAME = re.compile(r"([a-z]+)_(\d{3})_[a-z]")
SCHEME = re.compile(r"[A-Za-z][A-Za-z0-9+.-]*:")
SUFFIXES = (".md", ".rs", ".toml", ".yml", ".py")
SKIPPED_DIRS = {".git", "target"}


def slug(heading):
    """Gives the anchor that GitHub makes from the text of a heading."""
    text = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", heading)
    text = re.sub(r"[^\w\- ]", "", text.strip().lower())
    return text.replace(" ", "-")


def files_to_check():
    """Gives the path of each file that can have a link or an ID, sorted."""
    found = []
    for directory, subdirs, files in os.walk("."):
        kept = []
        for name in subdirs:
            if name not in SKIPPED_DIRS:
                kept.append(name)
        subdirs[:] = kept
        for name in files:
            if name.endswith(SUFFIXES):
                found.append(os.path.normpath(os.path.join(directory, name)))
    found.sort()
    return found


def numbered_lines(path):
    """Gives the lines of a file with their numbers. A Markdown document gives
    only the lines outside its code blocks."""
    found = []
    in_code = False
    with open(path, encoding="utf-8") as file:
        for number, line in enumerate(file, start=1):
            if path.endswith(".md") and line.lstrip().startswith("```"):
                in_code = not in_code
            elif not in_code:
                found.append((number, line))
    return found


def anchors_of(lines):
    """Gives the anchor of each heading. GitHub numbers the later ones of
    several headings with the same text."""
    anchors = []
    counts = {}
    for _, line in lines:
        match = HEADING.match(line)
        if match is None:
            continue
        anchor = slug(match.group(1))
        seen = counts.get(anchor, 0)
        counts[anchor] = seen + 1
        if seen > 0:
            anchor = anchor + "-" + str(seen)
        anchors.append(anchor)
    return anchors


def definitions(lines):
    """Gives each ID that a table row defines, with its line and the anchor of
    its section."""
    found = []
    anchors = anchors_of(lines)
    headings = 0
    for number, line in lines:
        if HEADING.match(line) is not None:
            headings += 1
            continue
        match = DEFINITION.match(line)
        if match is not None and headings > 0:
            found.append((number, match.group(1), anchors[headings - 1]))
    return found


def collect_ids(contents, problems):
    """Gives the home of each ID: its file and the anchor of its section."""
    homes = {}
    for path, lines in contents.items():
        if path not in (REQUIREMENTS, THREATS) and os.path.dirname(path) != SCENARIOS:
            continue
        for number, name, anchor in definitions(lines):
            if name in homes:
                problems.append((path, number, name + " is defined twice"))
            homes[name] = (path, anchor)
    return homes


def check_link(text, target, source, contents, homes):
    """Gives what is wrong with a relative link, or None."""
    path, _, anchor = target.partition("#")
    if path == "":
        path = source
    else:
        path = os.path.normpath(os.path.join(os.path.dirname(source), path))
    if not os.path.exists(path):
        return "no such file: " + path
    if anchor != "" and anchor not in anchors_of(contents.get(path, [])):
        return "no such heading in " + path + ": #" + anchor
    if path != REQUIREMENTS:
        return None
    for match in ID.finditer(text):
        home = homes.get(match.group(0))
        if home is not None and home != (path, anchor):
            return match.group(0) + " is in the section #" + home[1]
    return None


def check_line(line, source, contents, homes, prefixes):
    """Gives everything that is wrong in one line."""
    found = []
    if source.endswith(".md"):
        for text, target in LINK.findall(line):
            if SCHEME.match(target) is None:
                found.append(check_link(text, target, source, contents, homes))
    for prefix, number in ID.findall(line):
        name = prefix + "-" + number
        if prefix in prefixes and name not in homes:
            found.append("no requirement, threat or scenario has the ID " + name)
    problems = []
    for problem in found:
        if problem is not None:
            problems.append(problem)
    return problems


def check_tests(lines, homes):
    """Gives the line and the problem of each test whose name has no scenario."""
    problems = []
    is_test = False
    for number, line in lines:
        if TEST_ATTRIBUTE.match(line) is not None:
            is_test = True
            continue
        function = FUNCTION.search(line)
        if function is None or not is_test:
            continue
        is_test = False
        name = function.group(1)
        match = TEST_NAME.match(name)
        home = None
        if match is not None:
            home = homes.get(match.group(1).upper() + "-" + match.group(2))
        if home is None or os.path.dirname(home[0]) != SCENARIOS:
            problems.append((number, "the name of the test has no scenario: " + name))
    return problems


def main():
    contents = {}
    for path in files_to_check():
        contents[path] = numbered_lines(path)
    problems = []
    homes = collect_ids(contents, problems)
    prefixes = set()
    for name in homes:
        prefixes.add(name.partition("-")[0])
    for path, lines in contents.items():
        for number, line in lines:
            for problem in check_line(line, path, contents, homes, prefixes):
                problems.append((path, number, problem))
        if path.endswith(".rs"):
            for number, problem in check_tests(lines, homes):
                problems.append((path, number, problem))
    for path, number, problem in problems:
        print(path + ":" + str(number) + ": " + problem)
    print(str(len(contents)) + " files, " + str(len(homes)) + " IDs, " + str(len(problems)) + " problems")
    if problems:
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
