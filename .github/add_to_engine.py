"""Adds Gaea's crates to the engine's workspace, for CI.

The engine does not list Gaea yet, so its Cargo.toml needs a line per crate in
`members` and one in `[workspace.dependencies]`. Run from the engine's root, with
Gaea checked out at plugins/vendor/terrain. Does nothing if they are already there.
"""

from pathlib import Path

ROOT = "plugins/vendor/terrain"
# Package name and folder under ROOT ("" is the root crate).
CRATES = [
    ("terrain_plugin", ""),
    ("terrain_api", "api"),
    ("terrain_component", "component"),
    ("terrain_design", "design"),
    ("terrain_editor", "editor"),
    ("helio-pass-terrain", "feature"),
    ("terrain_world", "world"),
]


def add_after(text, anchor, lines):
    """Puts `lines` straight after the line that is exactly `anchor`."""
    marker = f"\n{anchor}\n"
    if text.count(marker) != 1:
        raise SystemExit(f"expected one '{anchor}' line in the engine's Cargo.toml")
    return text.replace(marker, marker + "".join(f"{line}\n" for line in lines))


def dependency(name, path):
    """The api crate's users choose its features themselves."""
    features = ", default-features = false" if name == "terrain_api" else ""
    return f'{name} = {{ path = "{path}"{features} }}'


def main():
    manifest = Path("Cargo.toml")
    text = manifest.read_text(encoding="utf-8")
    if ROOT in text:
        print("The engine already lists Gaea.")
        return
    folders = [(name, f"{ROOT}/{folder}".rstrip("/")) for name, folder in CRATES]
    text = add_after(text, "members = [", [f'    "{path}",' for _, path in folders])
    text = add_after(
        text,
        "[workspace.dependencies]",
        [dependency(name, path) for name, path in folders],
    )
    manifest.write_text(text, encoding="utf-8", newline="\n")
    print("Added Gaea to the engine's workspace.")


if __name__ == "__main__":
    main()
