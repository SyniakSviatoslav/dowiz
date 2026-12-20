#!/usr/bin/env python3
"""Write every generated consumer list of the map, from the three tables in this file.

    python3 -I map/_tools/consumers.py

- `effects/modules.md` (general map): each module of `MODULES`, its size, and the files of other modules that name it.
- `modules/worker-api/effects/clusters.md` and `routes.md`: the Worker's clusters (`CLUSTERS`) and its route table.
- `modules/money-and-cart/effects/consumers.md`: each noun of `NOUNS`, its pattern and every file that matches.

Reads the files git tracks (so build output and node_modules are out), skips map/ itself, and applies each
pattern line by line. To change a list, change a pattern here and rerun; never edit consumers.md by hand.
The same search by hand, from the repository root:
    git grep -lE 'PATTERN' -- '*.rs'          (add '*.js' '*.mjs' '*.ts' '*.html' for the rows marked rs+js)
Standard library only.
"""
import re
import subprocess
import sys
from pathlib import Path

RS = (".rs",)
JS = (".js", ".mjs", ".ts", ".html")
NOUNS = [  # (noun, card path under objects/, suffixes, pattern)
    ("currency", "money/currency.md", RS, r"money::Currency|money::\{[^}]*Currency|Currency::(from_code|All|Eur|Usd|EVERY)|\.minor_units\(\)"),
    ("money", "money/money.md", RS, r"money::Money\b|money::\{[^}]*\bMoney\b|money_guard::Money"),
    ("tax-law", "money/tax-law.md", RS, r"tax::(tax_of|summarise|RatePpm|TaxInput|TaxLine|TaxGroup|TaxSummary|\{)|money::(tax_of|summarise|RatePpm)"),
    ("wallet-journal", "money/wallet-journal.md", RS, r"ledger_account"),
    ("order-ledger", "money/order-ledger.md", RS, r"\b(reversed_leg|ledger_append|ledger_sum|reverse_transfer|EntryKind|post_earn)\b|money::\{[^}]*LedgerEntry"),
    ("line-guards", "money/line-guards.md", RS, r"\b(compute_line_total|assert_non_negative)\b"),
    ("order-total-estimate", "money/order-total-estimate.md", RS + JS, r"\b(FeeConfig|OrderTotalConfig|OrderTotalEstimate|compute_delivery_fee|estimate_order_total(_logic|_js)?)\b"),
    ("money-scale", "money/money-scale.md", RS + JS, r"MONEY_SCALE_MICRO|\bRATE_SCALE\b|tax::PPM"),
    ("till-money", "money/till-money.md", RS, r"command::till\b|till::fold|super::\{Money|pub type Money"),
    ("browser-money", "money/browser-money.md", JS, r"lib/money\.js|from '\./money\.js'|from '\.\./money\.js'"),
    ("slash-100 fallbacks", "money/browser-money.md", JS, r"'\$' *\+ *\(?(Math\.abs\()?(cents|minor)|\$\$\{Math\.round\(minor"),
    ("basket-pricer", "cart/basket-pricer.md", RS, r"price_basket\(|pricing::\{?(price_basket|Want|Line|Basket|Refusal)"),
    ("store-cart", "cart/store-cart.md", JS, r"dw_cart_|cartLines\(|lineUnit\("),
    ("kit-basket", "cart/kit-basket.md", JS, r"kit/basket\.js|dowiz\.basket\.|subtotalCents\("),
    ("kernel-order", "cart/kernel-order.md", RS, r"\bplace_order(_at|_logic|_priced|_js)?\(|compute_subtotal\(|compute_order_total\("),
    ("kernel-cart", "cart/kernel-cart.md", RS, r"(dowiz_core|dowiz_kernel|crate)::cart\b|\bPricedLine\b|\bformat_money\("),
    ("storefront-journey", "cart/storefront-journey.md", RS, r"(dowiz_core|dowiz_kernel)::storefront|\b(Journey|HubStatus|StorefrontSlug|FulfillmentChoice)\b"),
    ("other-carts", "cart/other-carts.md", RS, r"\b(CheckoutCart|CartSnapshot|OrderDraft)\b"),
    ("payment-fx", "fx/payment-fx.md", RS + JS, r"pay::fx|fx::(convert|settle|Settled|RATE_SCALE)|\brate_ppm\b|amount_in_order_currency|\b(ratePpm|convertPpm)\("),
    ("display-rates", "fx/display-rates.md", RS + JS, r"public/rates|loadRates\(|ordering::rates|Money\.convert\(|rates\.ppm"),
    ("all-to-eur", "fx/all-to-eur.md", RS + JS, r"\bconvert_all_to_eur_cents\b"),
    ("product-price", "prices/product-price.md", RS, r"modifiers::price\(|modifiers::groups_of\(|\"price\": *body\.price"),
    ("delivery-fee", "prices/delivery-fee.md", RS + JS, r"fulfilment::fee\(|\btripFee\(|pub fn fee\("),
    ("price-catalog", "prices/price-catalog.md", RS, r"\b(PriceCatalog|PriceEntry|PriceableLeaf|CatalogNode|PriceComponent|resolve_line|validate_tree)\b"),
    ("owner-price-parse", "prices/owner-price-parse.md", RS, r"\b(parse_price_minor|apply_menu_edit|place_order_with_menu_price)\b"),
]


W = "workers/api/src/"
P = "workers/api/public/"
S = W + "services/"
# (cluster, path prefixes it owns; the longest prefix over all clusters wins, extra name pattern or None).
# A Worker module path under workers/api/src also gives a name pattern by itself (see cluster_patterns).
CLUSTERS = [
    ("edge", [W + "lib.rs", W + "routes_table/", W + "edge", W + "body", W + "wire", W + "auth", W + "accounts",
              W + "identity_store.rs", W + "idempotency/", W + "rail.rs", S + "identity/", S + "authority_first",
              S + "mod.rs", S + "console_routes/", S + "money_routes/", S + "public_routes/", S + "links/",
              "workers/api/Cargo", "workers/api/wrangler.toml", "workers/api/scripts/"], None),
    ("venue-object", [W + "hubdo", W + "hubstore", W + "scheme.rs", W + "quarantine.rs", W + "rebuild", W + "fold",
                      W + "project.rs", W + "gauges.rs", W + "image_err.rs", W + "cron", W + "live.rs", W + "outbox",
                      W + "platform_store.rs", W + "cloud", W + "witness/"], None),
    ("orders", [W + "command", W + "storefront", W + "owner", W + "exceptions", W + "print_rail", W + "bell_route",
                W + "live_eta", S + "orders/"], None),
    ("pay", [W + "command/pay/", W + "command/refund/", W + "command/till", W + "command/tips", W + "stripe",
             W + "wallet"], r"command::(pay|refund|till|tips)\b"),
    ("ordering", [S + "ordering/"], None),
    ("fiscal", [W + "fiscal", W + "ebills"], None),
    ("catalogue", [W + "catalog_edit", W + "catalog_history", W + "recipe", S + "catalogue", S + "catalogue_r"], None),
    ("customers", [S + "customers/", S + "loyalty/", W + "privacy"], None),
    ("outreach", [W + "notify", W + "channels", W + "social", S + "campaigns/", S + "engagement/"], None),
    ("assist", [W + "assist.rs", W + "mcp", W + "integrations.rs", W + "learn", S + "engagement/ai", S + "engagement/assist",
                S + "engagement/voice"], r"engagement::(ai|assist|voice)\b"),
    ("booking", [W + "booking"], None),
    ("courier", [W + "courier", W + "eta", S + "courier/"], None),
    ("back-office", [S + "operations/", S + "analytics/", S + "finance"], None),
    ("platform", [W + "platform.rs", W + "platform_admins", W + "bootstrap.rs", W + "waitlist.rs", W + "version",
                  W + "errlog.rs", W + "otel", S + "venue/"], None),
]
ASSET = r"[\"'(/](%s)/[\w./-]+\.(js|mjs|css|html|wasm|json)"
# (module, universe, path prefixes it owns, name pattern or None). A file no prefix owns belongs to `documents`.
MODULES = [
    ("worker-api", "live", ["workers/api/"], r"workers/api\b"),
    ("ui-lib", "live", [P + "lib/", P + "sw.js", P + "app.js", P + "_headers", P + "tsconfig.json", "tools/gen-vocab/"], ASSET % "lib"),
    ("ui-admin", "live", [P + "admin/"], ASSET % "admin"),
    ("ui-kit", "live", [P + "kit/", P + "ui-gallery/"], ASSET % "kit"),
    ("ui-store", "live", [P + "store/"], ASSET % "store"),
    ("ui-room", "live", [P + "room/", "crates/dowiz-hub-wasm/", "crates/dowiz-canvas/"], ASSET % "room"),
    ("ui-courier", "live", [P + "courier/"], ASSET % "courier"),
    ("ui-platform", "live", [P + "platform/", P + "wiki/", P + "learn/"], ASSET % "platform|wiki|learn"),
    ("dowiz-core", "live", ["crates/dowiz-core/"], r"\bdowiz[_-]core\b"),
    ("kernel", "live", ["kernel/"], r"\bdowiz[_-]kernel\b"),
    ("dowiz-hub", "live", ["crates/dowiz-hub/"], r"\bdowiz[_-]hub\b(?![_-]wasm)"),
    ("einfile", "live", ["crates/einfile-", "crates/einstore/", "crates/es-bench/"], r"\b(einstore|einfile[_-]\w+)\b"),
    ("watch", "live", ["workers/watch/"], r"workers/watch|dowiz-watch"),
    ("gates-deploy", "live", ["tools/deploy/", "tools/gates/", "tools/ci/", "tools/live-proof/", "tools/live-checks/",
                              "tools/verify/", "tools/evals/", "tools/restore-drill/", "tools/seal-open/", ".github/",
                              "scripts/"], r"tools/(deploy|gates|ci|live-proof|live-checks|verify|evals)/"),
    ("e2e", "live", ["e2e/"], r"(?<![\w.-])e2e/[\w./-]+"),
    ("engine", "leftover", ["engine/"], r"\bdowiz[_-]engine\b"),
    ("apps-courier", "leftover", ["apps/"], r"\bdowiz[_-]courier\b"),
    ("wasm", "leftover", ["wasm/"], r"\bdowiz[_-]wasm\b"),
    ("web", "leftover", ["web/"], None),
    ("mesh-adapter", "leftover", ["mesh-adapter/"], r"\bdowiz[_-]mesh[_-]adapter\b"),
    ("adapters", "leftover", ["payment-adapters/", "intake-adapters/", "node/"], r"\b(payment|intake)[_-]adapters\b|\bdowiz[_-]node\b"),
    ("agent-lane", "leftover", ["agent-facade/", "agent-loop/", "agent-adapters/", "llm-adapters/", "agent-governance-wasm/"],
     r"\b(agent[_-](facade|loop|adapters)|llm[_-]adapters)\b"),
    ("bebop-lang", "leftover", ["bebop-lang/"], r"bebop-lang/"),
    ("tools-misc", "leftover", ["tools/"], None),
    ("deploy-units", "leftover", ["deploy/", "docker/"], None),
    ("docs", "leftover", ["docs/"], None),
    ("agent-config", "leftover", [".claude/", ".agents/", ".opencode/", ".specify/", ".impeccable/", ".review/", "loops/",
                                  "agent/", "openspec/", "specs/"], None),
    ("documents", "leftover", [], None),
    ("loose-ts", "ghost", ["arc/", "environment/", "geo/", "mode/", "offline/", "microphysics/", "agent-governance/",
                           "webgl/", "expanded-types.ts"], None),
    ("packages", "ghost", ["packages/"], None),
    ("spikes-and-output", "ghost", ["spikes/", "temp/", "rebuild/", "bebop2/", "public/", "qa-shots/",
                                    "qa-onboarding-shots/", "dogfood-output/", "playwright-report/"], None),
]
ROUTE = re.compile(r'^\s*\.(get|post|put|delete|patch|on|head|options)(_async)?\("([^"]+)",\s*(.*)$')
KIND = re.compile(r"Kind::(\w+)\s*=>\s*Box::pin\(([\w:]+)\(")


def cluster_of(rel, owned):
    """The cluster that owns a path (longest prefix), or its top-level folder in brackets."""
    best = max((p for p in owned if rel.startswith(p)), key=len, default=None)
    return owned[best] if best else "(" + rel.split("/")[0] + ")"


def cluster_patterns():
    """Per cluster: (pattern over the Worker's Rust, pattern over every searched file)."""
    tops, out = {}, {}
    for name, paths, _extra in CLUSTERS:
        for p in paths:
            if p.startswith(S) and p != S + "mod.rs":
                tops.setdefault(name, set()).add("services::" + p[len(S):].strip("/").split(".")[0].replace("/", "::"))
            elif p.startswith(W) and "/" not in p[len(W):].rstrip("/") and p != W + "lib.rs":
                tops.setdefault(name, set()).add(p[len(W):].strip("/").split(".")[0])
    for name, _paths, extra in CLUSTERS:
        mods = sorted(tops.get(name, ()))
        bare = [m for m in mods if "::" not in m]
        svc = [m.split("::", 1)[1] for m in mods if "::" in m]
        parts = [r"(?<![\w:])(crate::)?(%s)::" % "|".join(bare)] if bare else []
        parts += [r"\b(%s)::" % "|".join(s.replace("::", "::") for s in svc)] if svc else []
        worker_rx = re.compile("|".join(parts)) if parts else None
        out[name] = (worker_rx, re.compile(extra) if extra else None)
    return out


def write_clusters(repo, map_dir, all_files):
    """effects/clusters.md (sizes, who names whom) and effects/routes.md (every route, by owning cluster)."""
    owned = {p: name for name, paths, _ in CLUSTERS for p in paths}
    names = [n for n, *_ in CLUSTERS]
    size = {n: [0, 0] for n in names}
    for rel in all_files:
        c = cluster_of(rel, owned)
        if c in size:
            size[c][0] += 1
            size[c][1] += "/tests" in rel or "/test/" in rel or rel.endswith((".test.mjs", ".test.js", ".test.sh", "tests.rs"))
    rxs = cluster_patterns()
    named_by = {n: {} for n in names}
    text_of = {}
    for rel in all_files:
        if not rel.endswith(RS + JS + (".toml", ".sh", ".yml")) or rel.startswith(map_dir.name + "/"):
            continue
        try:
            text_of[rel] = (repo / rel).read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        src = cluster_of(rel, owned)
        for n in names:
            if n == src:
                continue
            worker_rx, any_rx = rxs[n]
            if (worker_rx and rel.startswith(W) and worker_rx.search(text_of[rel])) or (any_rx and any_rx.search(text_of[rel])):
                named_by[n].setdefault(src, []).append(rel)
    out = ["<!-- generated by _tools/consumers.py; do not edit -->", "# Clusters: size, and which files outside each one name it", "",
           f"Over {len(all_files)} tracked files. A file belongs to the cluster with the longest matching path prefix in",
           "`_tools/consumers.py` (`CLUSTERS`); other files are grouped by top-level folder, in brackets. \"Names it\" is a",
           "text match (a module path, a crate name or an asset path), tests and comments included: a list of files to",
           "open, never a proof of a call. `test` counts files under a `tests` folder or named `*.test.*` / `tests.rs`.", ""]
    for n in names:
        total = sum(len(v) for v in named_by[n].values())
        out += [f"## {n}", f"{size[n][0]} files ({size[n][1]} test); named by {total} files outside it.", ""]
        for src in sorted(named_by[n], key=lambda s: (s.startswith("("), s)):
            rels = sorted(named_by[n][src])
            short = [r[len(W):] if r.startswith(W) else (r[len(P):] if r.startswith(P) else r) for r in rels]
            shown = ", ".join(short[:40]) + (f", and {len(short) - 40} more" if len(short) > 40 else "")
            out.append(f"- from `{src}` ({len(rels)}): {shown}")
        out.append("")
    dest = map_dir / "modules" / "worker-api" / "effects"
    dest.mkdir(parents=True, exist_ok=True)
    (dest / "clusters.md").write_text("\n".join(out), encoding="utf-8", newline="\n")
    relayed = dict(KIND.findall(text_of.get(W + "hubdo/command/relayed.rs", "")))
    by = {}
    count = 0
    for i, line in enumerate(text_of.get(W + "lib.rs", "").splitlines(), 1):
        m = ROUTE.match(line)
        if not m:
            continue
        count += 1
        k = re.search(r"routed(?:_slug)?\(Kind::(\w+)\)", m.group(4))
        h = re.search(r"edge::run\(r, c, ([\w:]+)\)", m.group(4)) or re.search(r"^([a-z_][\w:]+)\)", m.group(4))
        handler = relayed.get(k.group(1), "Kind::" + k.group(1)) if k else (h.group(1) if h else "(inline)")
        mod = "/".join(re.sub(r"^(crate::)?(services::)?", "", handler).split("::")[:-1])
        roots = [W, S] + sorted({S + f[len(S):].split("/")[0] + "/" for f in all_files if f.startswith(S) and "/" in f[len(S):]})
        path = next((r + mod for r in roots if any(f.startswith((r + mod + "/", r + mod + ".rs")) for f in all_files)), W + mod)
        owner = cluster_of(path + "/", owned) if cluster_of(path + "/", owned) in size else cluster_of(path + ".rs", owned)
        by.setdefault(owner, []).append(f"- `{m.group(1).upper()} {m.group(3)}` `lib.rs:{i}` {'in the venue object: ' if k else ''}`{handler}`")
    out = ["<!-- generated by _tools/consumers.py; do not edit -->", "# Routes: every route of the Worker, by owning cluster", "",
           f"{count} routes read from `workers/api/src/lib.rs`. A route written `routed(Kind::X)` runs its handler inside the",
           "venue's Durable Object; its handler is read from `workers/api/src/hubdo/command/relayed.rs`. The owner is the",
           "cluster of the handler's file.", ""]
    for owner in sorted(by):
        out += [f"## {owner}", f"{len(by[owner])} routes.", ""] + by[owner] + [""]
    (dest / "routes.md").write_text("\n".join(out), encoding="utf-8", newline="\n")
    print(f"wrote modules/worker-api/effects/clusters.md and routes.md: {len(names)} clusters, {count} routes")
    return text_of


def write_modules(map_dir, all_files, text_of):
    """effects/modules.md of the general map: each module's size, and which files of other modules name it."""
    owned = {p: name for name, _u, paths, _ in MODULES for p in paths}
    module = lambda rel: owned[max((p for p in owned if rel.startswith(p)), key=len)] if any(rel.startswith(p) for p in owned) else "documents"
    size = {n: 0 for n, *_ in MODULES}
    for rel in all_files:
        size[module(rel)] += 1
    named_by = {n: {} for n in size}
    for rel, text in text_of.items():
        src = module(rel)
        for n, _u, _paths, pat in MODULES:
            if pat and n != src and re.search(pat, text):
                named_by[n].setdefault(src, []).append(rel)
    out = ["<!-- generated by _tools/consumers.py; do not edit -->", "# Modules: size, and which files of other modules name each one", "",
           f"Over {len(all_files)} tracked files outside `map/`. A file belongs to the module with the longest matching path",
           "prefix in `_tools/consumers.py` (`MODULES`); a file no prefix owns belongs to `documents`. \"Names it\" is a text",
           "match on a crate name or an asset path in `.rs`, `.js`, `.mjs`, `.ts`, `.html`, `.toml`, `.sh` and `.yml` files,",
           "tests and comments included: a list of files to open, never a proof of a call.", "",
           "| Module | Universe | Files | Named by (files, per module) |", "|---|---|---|---|"]
    for n, u, _paths, pat in MODULES:
        who = ", ".join(f"{s} {len(v)}" for s, v in sorted(named_by[n].items(), key=lambda kv: -len(kv[1]))) or ("-" if pat else "no pattern")
        out.append(f"| `{n}` | {u} | {size[n]} | {who} |")
    out.append("")
    for n, _u, _paths, pat in MODULES:
        if not named_by[n]:
            continue
        out += [f"## {n}", "```", pat, "```", ""]  # fenced: a pattern can look like a markdown link
        for src, rels in sorted(named_by[n].items(), key=lambda kv: -len(kv[1])):
            rels = sorted(rels)
            out.append(f"- from `{src}` ({len(rels)}): " + ", ".join(rels[:20]) + (f", and {len(rels) - 20} more" if len(rels) > 20 else ""))
        out.append("")
    (map_dir / "effects").mkdir(exist_ok=True)
    (map_dir / "effects" / "modules.md").write_text("\n".join(out), encoding="utf-8", newline="\n")
    print(f"wrote effects/modules.md: {len(MODULES)} modules")


OWNED = {p: name for name, _u, paths, _ in MODULES for p in paths}
MODULE_OF = {}


def module_of(rel):
    if rel not in MODULE_OF:
        best = max((p for p in OWNED if rel.startswith(p)), key=len, default=None)
        MODULE_OF[rel] = OWNED[best] if best else "documents"
    return MODULE_OF[rel]


def write_parts(map_dir, text_of, module, title, parts, note):
    """modules/<module>/effects/consumers.md: for each part (name, regex), the files of OTHER modules that name it."""
    rows, detail = [], []
    names, find = parts
    found = {n: [] for n in names}
    for rel, text in text_of.items():  # one pass per file: every part it names
        if module_of(rel) != module:
            for n in find(text) & found.keys():
                found[n].append(rel)
    parts = names
    for name in names:
        hits = sorted(found[name])
        by = {}
        for rel in hits:
            by.setdefault(module_of(rel), []).append(rel)
        who = ", ".join(f"{m} {len(v)}" for m, v in sorted(by.items(), key=lambda kv: -len(kv[1]))) or "-"
        rows.append(f"| `{name}` | {len(hits)} | {who} |")
        if hits:
            short = [r[len(W):] if r.startswith(W) else (r[len(P):] if r.startswith(P) else r) for r in hits]
            detail.append(f"- `{name}`: " + ", ".join(short[:30]) + (f", and {len(short) - 30} more" if len(short) > 30 else ""))
    out = ["<!-- generated by _tools/consumers.py; do not edit -->", f"# Consumers: {title}", "", note,
           "A match is a mention in a file of another module, tests and comments included. Paths under `workers/api/src/`",
           "and `workers/api/public/` are shown without that prefix; at most 30 files are listed per part.", "",
           "| Part | Files outside the module | Per module |", "|---|---|---|"] + rows + ["", "## The files", ""] + detail + [""]
    dest = map_dir / "modules" / module / "effects"
    dest.mkdir(parents=True, exist_ok=True)
    (dest / "consumers.md").write_text("\n".join(out), encoding="utf-8", newline="\n")
    print(f"wrote modules/{module}/effects/consumers.md: {len(parts)} parts")


def crate_parts(repo, lib_rs, idents):
    """One part per `pub mod` of a crate's lib.rs: named as `ident::mod`, alone or inside a `use ident::{...}` list."""
    mods = re.findall(r"^pub mod (\w+);", (repo / lib_rs).read_text(encoding="utf-8"), re.M)
    one, many, key = re.compile(r"\b(?:%s)::(\w+)" % idents), re.compile(r"\b(?:%s)::\{([^}]*)\}" % idents), idents.split("|")

    def find(text):
        if not any(k in text for k in key):
            return set()
        return set(one.findall(text)) | {w for body in many.findall(text) for w in re.findall(r"\w+", body)}

    return sorted(mods), find


def asset_parts(all_files, folder):
    """One part per script directly in a public folder (and its ui/index.js): named by its served path."""
    names = sorted(f[len(P):] for f in all_files if f.startswith(folder) and f.endswith((".js", ".mjs"))
                   and ".test." not in f and (f.count("/") == folder.count("/") or f.endswith("/ui/index.js")))
    served = re.compile(r"(?<![\w-])(%s[\w./-]+\.m?js)['\"]" % re.escape(folder[len(P):]))
    return names, lambda text: set(served.findall(text))


def main():
    map_dir = Path(__file__).resolve().parent.parent
    repo = map_dir.parent
    listed = subprocess.run(["git", "-C", str(repo), "ls-files", "-z"], capture_output=True, check=True)
    every = [p for p in listed.stdout.decode("utf-8", "replace").split("\0") if p]
    every = [p for p in every if not p.startswith(map_dir.name + "/")]
    text_of = write_clusters(repo, map_dir, every)
    write_modules(map_dir, every, text_of)
    write_parts(map_dir, text_of, "dowiz-hub", "each public module of `dowiz-hub`", crate_parts(repo, "crates/dowiz-hub/src/lib.rs", "dowiz_hub"),
                "Parts are the `pub mod` lines of `crates/dowiz-hub/src/lib.rs`, searched as `dowiz_hub::<mod>`.")
    write_parts(map_dir, text_of, "dowiz-core", "each public module of `dowiz-core`",
                crate_parts(repo, "crates/dowiz-core/src/lib.rs", "dowiz_core|dowiz_kernel"),
                "Parts are the `pub mod` lines of `crates/dowiz-core/src/lib.rs`, searched as `dowiz_core::<mod>` or, through the facade, `dowiz_kernel::<mod>`; files of `kernel` itself are counted, since the facade is another module.")
    write_parts(map_dir, text_of, "ui-lib", "each script of `workers/api/public/lib/`", asset_parts(every, P + "lib/"),
                "Parts are the scripts directly in `lib/` plus `lib/ui/index.js`, searched as the path `lib/<file>` ending a quoted string.")
    wanted = RS + JS
    files = [p for p in listed.stdout.decode("utf-8", "replace").split("\0")
             if p.endswith(wanted) and not p.startswith(map_dir.name + "/")]
    compiled = [(n, card, suf, pat, re.compile(pat)) for n, card, suf, pat in NOUNS]
    hits = {n: [] for n, *_ in NOUNS}
    for rel in files:
        try:
            lines = (repo / rel).read_text(encoding="utf-8", errors="replace").splitlines()
        except OSError:
            continue
        for n, _card, suf, _pat, rx in compiled:
            if rel.endswith(suf) and any(rx.search(line) for line in lines):
                hits[n].append(rel)
    out = ["<!-- generated by _tools/consumers.py; do not edit -->", "# Consumers: every tracked file that names each noun", "",
           f"Searched {len(files)} tracked `.rs`, `.js`, `.mjs`, `.ts` and `.html` files outside `map/`. A match is a",
           "mention, tests and comments included; the card says which mentions are callers.", ""]
    for n, card, suf, pat, _rx in compiled:
        kinds = "rs+js" if suf == RS + JS else ("js" if suf == JS else "rs")
        out += [f"## {n}", f"[{card}](../objects/{card}), {len(hits[n])} files, {kinds}, pattern `{pat}`", ""]
        by_dir = {}
        for rel in sorted(hits[n]):
            parts = rel.split("/")
            depth = min(len(parts) - 1, 3 if parts[0] in ("crates", "workers") else 1)  # group by crate or top folder
            by_dir.setdefault("/".join(parts[:depth]), []).append("/".join(parts[depth:]))
        out += [f"- `{d}/`: {', '.join(names)}" for d, names in by_dir.items()] + [""]
    (map_dir / "modules" / "money-and-cart" / "effects" / "consumers.md").write_text("\n".join(out), encoding="utf-8", newline="\n")
    print(f"wrote effects/consumers.md: {len(NOUNS)} nouns over {len(files)} files")
    return 0


if __name__ == "__main__":
    sys.exit(main())
