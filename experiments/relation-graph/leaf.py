"""Add many-to-many relations whose targets sit outside or inside the big relation cycle.

Starts from the mirror without its four belongs_to_many fields (has_many still ties the 28 models
into one cycle), adds N plain models `Leaf0..`, and gives Task, Project, Organization and Comment
belongs_to_many fields to them in turn. With `back`, each leaf also belongs_to Project, so it can
reach the cycle again and joins it.

usage: python3 leaf.py <count> <outside|back>
"""

import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
HOSTS = ["Task", "Project", "Organization", "Comment"]


def main():
    count, placement = int(sys.argv[1]), sys.argv[2]
    subprocess.run([sys.executable, os.path.join(HERE, "mirror.py"), "no_belongs_to_many"], check=True, stdout=subprocess.DEVNULL)
    path = os.path.join(HERE, "src/lib.rs")
    with open(path) as f:
        text = f.read()

    for i in range(count):
        host = HOSTS[i % len(HOSTS)]
        field = f"    #[belongs_to_many(table = \"leaf{i}_links\")]\n    pub leaves{i}: BelongsToMany<Leaf{i}>,\n"
        text, found = re.subn(rf"(pub struct {host} \{{\n(?:.*\n)*?)\}}", lambda m: m.group(1) + field + "}", text, count=1)
        assert found == 1, host

        back = "    pub project_id: i64,\n    #[belongs_to]\n    pub project: BelongsTo<Project>,\n" if placement == "back" else ""
        text += f"#[model]\npub struct Leaf{i} {{\n    pub id: i64,\n{back}}}\n\n"

    with open(path, "w") as f:
        f.write(text)
    print(f"{count} belongs_to_many to leaves ({placement})")


if __name__ == "__main__":
    main()
