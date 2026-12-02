"""Mirror Taskboard's model relation graph: same models, relation fields and foreign keys, no other columns or code."""
import os, re, sys
SRC = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../apps/taskboard/rust-split/crates/core/src/models")
mode = sys.argv[1]  # full | belongs_to_only | none | ...
only_btm = sys.argv[2] if len(sys.argv) > 2 else None  # keep just this Model.field belongs_to_many
models = {}
for name in sorted(os.listdir(SRC)):
    if not name.endswith(".rs") or name == "mod.rs":
        continue
    text = open(os.path.join(SRC, name)).read()
    for m in re.finditer(r"#\[model[^\]]*\]\s*(?:#\[[^\]]*\]\s*)*pub struct (\w+) \{(.*?)\n\}", text, re.S):
        models[m.group(1)] = m.group(2)
snake = lambda s: re.sub(r"(?<!^)(?=[A-Z])", "_", s).lower()
out = ["#![allow(dead_code)]", "use laravel::model::{BelongsTo, BelongsToMany, HasMany, model};", ""]
for model, body in models.items():
    fields, fk = ["    pub id: i64,"], set()
    for attr, decl in re.findall(r"#\[((?:belongs_to_many|belongs_to|has_many)[^\]]*)\]\s*(pub \w+: [^,]+,)", body):
        kind = attr.split("(")[0]
        keep = {"none": set(), "belongs_to_only": {"belongs_to"}, "no_belongs_to_many": {"belongs_to", "has_many"},
                "no_has_many": {"belongs_to", "belongs_to_many"}, "full": {"belongs_to", "has_many", "belongs_to_many"}}[mode]
        if kind not in keep:
            continue
        if only_btm and kind == "belongs_to_many" and f"{model}.{re.match(r'pub (\w+)', decl).group(1)}" not in only_btm.split(","):
            continue
        args = re.findall(r'(\w+) = ("[^"]*")', attr)
        attr = kind + (f"({', '.join(f'{k} = {v}' for k, v in args)})" if args else "")
        field, ty = re.match(r"pub (\w+): (.+),", decl).groups()
        if kind == "belongs_to":
            key = (re.search(r'foreign_key = "(\w+)"', attr) or [None, f"{field}_id"])[1]
            if key not in fk:
                optional = ty.startswith("BelongsTo<Option")
                fields.append(f"    pub {key}: {'Option<i64>' if optional else 'i64'},")
                fk.add(key)
        fields += [f"    #[{attr}]", f"    {decl}"]
    # has_many children need the parent's foreign key; keep any column the real model declares as *_id
    for col, ty in re.findall(r"pub (\w+_id): (Option<i64>|i64),", body):
        if col not in fk:
            fields.append(f"    pub {col}: {ty},")
            fk.add(col)
    out += ["#[model]", f"pub struct {model} {{", *fields, "}", ""]
open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "src/lib.rs"), "w").write("\n".join(out) + "\n")
print(len(models), "models")
