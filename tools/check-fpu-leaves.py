"""Find E1 integer leaves from main.elf, linked ram.bin and MAP.txt.
Optionally rank by prof.txt. Verify the checked-in table or regenerate with --write.
"""

import argparse
import hashlib
import re
import struct
from functools import cache
from itertools import pairwise
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1] / "crates"
MEMMOVE = 0x802DEF74
COPY_LONGS = {
    0x802DF0E4: "copy_longs_aligned",
    0x802DF1A0: "copy_longs_rev_aligned",
    0x802DF248: "copy_longs_unaligned",
    0x802DF308: "copy_longs_rev_unaligned",
}
SLEEPERS = {
    0x800D08A0,
    0x80163280,
    0x80194C50,
    0x801B2F40,
    0x801B5D80,
    0x801DFA50,
    0x8027A750,
    0x802ADDA0,
    0x802BCDE0,
    0x802D6560,
}


def addresses(source, name):
    table = source.split("const " + name + ": &[u32] = &[", 1)[1].split("];", 1)[0]
    return {
        int(a, 16) for a in re.findall(r"0x[\da-fA-F_]+", re.sub("//.*", "", table))
    }


def executable(elf):
    if elf[:6] != b"\x7fELF\x01\x02" or elf[18:20] != b"\x00\x14":
        raise ValueError("expected a big-endian ELF32 PowerPC image")
    offset = struct.unpack_from(">I", elf, 28)[0]
    stride, count = struct.unpack_from(">HH", elf, 42)
    for i in range(count):
        kind, pos, va, _, size, _, flags = struct.unpack_from(
            ">7I", elf, offset + i * stride
        )
        if kind == 1 and flags & 1:
            yield va, elf[pos : pos + size]


# Only integer arithmetic, integer loads/stores, and branches proved local.
# Opcode 31 also contains FP, system and cache instructions. Admit individual XOs.
INTEGER_XO = {
    0,
    8,
    10,
    11,
    19,
    23,
    24,
    26,
    28,
    32,
    40,
    55,
    60,
    75,
    87,
    104,
    119,
    124,
    136,
    138,
    144,
    151,
    183,
    200,
    202,
    215,
    232,
    234,
    235,
    247,
    266,
    279,
    284,
    311,
    316,
    343,
    375,
    407,
    412,
    439,
    444,
    459,
    476,
    491,
    536,
    792,
    824,
    922,
    954,
}
INTEGER_OP = {7, 8, 10, 11, 12, 13, 14, 15, 20, 21, 23, *range(24, 30), *range(32, 48)}


def check_code(pc, code):
    """Return direct callees. Reject unknown control flow, including padding targets."""
    words = list(struct.unpack(f">{len(code) // 4}I", code))
    while words and words[-1] == 0:
        words.pop()
    if not words or (words[-1] != 0x4E800020 and words[-1] & 0xFC000003 != 0x48000000):
        raise ValueError("missing final return or tail branch")
    calls = set()
    for i, w in enumerate(words):
        op = w >> 26
        if op in INTEGER_OP or (op == 31 and (w >> 1) & 1023 in INTEGER_XO):
            continue
        if w & 0xFC00FFFF == 0x4C000020:  # bclr, no link
            continue
        if w & 0xFC1FFFFF == 0x7C0903A6:  # mtctr for counted loops, never bctr
            continue
        if op in (16, 18) and not w & 2:
            sign = 1 << (15 if op == 16 else 25)
            delta = ((w & (2 * sign - 4)) ^ sign) - sign
            target = i + delta // 4
            if (
                not w & 1
                and 0 <= target < len(words)
                and target != i
                and i != len(words) - 1
            ):
                continue
            if (
                op == 18
                and not 0 <= target < len(words)
                and (not w & 1 or pc in (0x800046B4, MEMMOVE))
            ):
                calls.add(pc + target * 4)
                continue
        # The reviewed memset and memmove wrappers save and restore LR.
        if pc in (0x800046B4, MEMMOVE) and w in (0x7C0802A6, 0x7C0803A6):
            continue
        raise ValueError(f"unapproved instruction at +{4 * i:#x}")
    return calls


def rel_sections(ram):
    """Read the linked E1 section tables, as resolve_rel_address_in_memory does."""

    def word(addr):
        if not 0x80000000 <= addr <= 0x80000000 + len(ram) - 4 or addr % 4:
            raise ValueError("invalid module pointer")
        return struct.unpack_from(">I", ram, addr - 0x80000000)[0]

    sections = {}
    prev, header = 0, word(0x800030C8)
    while header:
        module = word(header)
        if module in sections or word(header + 8) != prev or word(header + 12) < 2:
            raise ValueError("invalid module chain")
        text = word(header + 16) + 8
        base, size = word(text) & ~1, word(text + 4)
        if not word(text) & 1 or not size or size % 4:
            raise ValueError("invalid REL text")
        word(base)
        word(base + size - 4)
        sections[module] = base, base + size
        prev, header = header, word(header + 4)
    return sections


# The generated integer view methods have one-line bodies. Check the actual
# type and accessor together: unk_0, for example, can be either f32 or u32.
@cache
def accessors():
    views = set()
    fields = {}
    source = (ROOT.parent / "src/game/layouts.rs").read_text(encoding="utf-8")
    for name, block in re.findall(r"(?ms)^impl (\w+) \{(.*?)^}", source):
        for method, line in re.findall(r"fn (\w+)([^\n]+)", block):
            field = re.fullmatch(
                r"\(&self\) -> (\w+) \{ \1 \{ addr: self\.addr \+ Self::OFFSET_[A-Z0-9_]+ as u32 \} \}",
                line.strip(),
            )
            if field:
                fields[name, method] = field[1]
            if method.endswith("_addr") and re.fullmatch(
                r"\(&self\) -> u32 \{ self\.addr \+ Self::OFFSET_[A-Z0-9_]+ as u32 \}",
                line.strip(),
            ):
                views.add((name, method))
            if re.search(
                r"platform::(?:read|write)_[iu](?:8|16|32|64)\(", line
            ) and not re.search(r"f32|f64|call|guest_fn", line):
                views.add((name, method))
    return views, {name for name, _ in views | fields.keys()}, fields


@cache
def module_text(module):
    path = ROOT.parent.joinpath("src", *module.split("::"))
    file = path.with_suffix(".rs")
    if not file.exists():
        file = path / "mod.rs"
    if not file.exists():
        return ""
    return re.sub(r"//[^\n]*", "", file.read_text(encoding="utf-8"))


@cache
def functions(module):
    text = module_text(module)
    result = {}
    for m in re.finditer(
        r"(?m)^(?:#\[inline\]\s*)?(?:pub(?:\([^)]*\))? )?(?:const |unsafe )*fn (\w+)\([^{};]*\{",
        text,
    ):
        depth = 1
        for brace in re.compile("[{}]").finditer(text, m.end()):
            depth += 1 if brace[0] == "{" else -1
            if not depth:
                name = m[1]
                result[name] = (
                    text[m.start() : brace.end()] if name not in result else ""
                )
                break
    return result


@cache
def address_constants(module):
    """Only unambiguous module-level literal addresses."""
    result = {}
    for name, addr in re.findall(
        r"(?m)^(?:pub\(crate\) )?const (\w+): usize = (0x[0-9a-fA-F_]+);$",
        module_text(module),
    ):
        result[name] = addr if name not in result else None
    return result


@cache
def rel_text():
    """Use the same section-1 placeholder addresses as platform::rel."""
    text = (ROOT.parent / "src/platform.rs").read_text(encoding="utf-8")
    table = text.split("pub const REL_SECTIONS:", 1)[1].split("];", 1)[0]
    return {
        int(mid): (int(start, 16), int(size, 16))
        for start, size, mid in re.findall(r"\((0x\w+), (0x\w+), (\d+), 1\)", table)
    }


@cache
def game_import(module):
    """Resolve a unique top-level game-module glob."""
    imports = re.findall(r"(?m)^use crate::(game::\w+)::\*;", module_text(module))
    return imports[0] if len(imports) == 1 else None


@cache
def abi_macro(n):
    """Verify the integer-only macro expansion before treating it as callN."""
    args = ["$" + letter for letter in "abcdef"[:n]]
    params = ", ".join(arg + ":expr" for arg in args)
    casts = ", ".join(arg + " as u32" for arg in args)
    expected = (
        f"macro_rules! abi_call{n} {{ ($addr:expr, {params} $(,)?) => {{ "
        f"platform::call{n}($addr, {casts}) }}; }}"
    )
    text = module_text("game::bases")
    return (
        text.count(f"macro_rules! abi_call{n} ") == 1
        and expected in " ".join(text.split())
        and f"pub(crate) use abi_call{n};" in text
    )


@cache
def imports_platform(module, binding):
    direct = "platform" if binding == "self" else "platform::" + binding
    pattern = (
        rf"use crate::(?:{direct}\s*;|platform::\s*\{{[^{{}};]*\b{binding}\s*[,}}])"
    )
    parent = game_import(module)
    return re.search(r"(?m)^(?:pub\(crate\) )?" + pattern, module_text(module)) or (
        parent and re.search(r"(?m)^pub\(crate\) " + pattern, module_text(parent))
    )


def integer_call_args(module, source, targets, rel=None):
    """Resolve platform calls and leave all arguments in the Rust scan."""
    parent = game_import(module)
    if parent == "game::bases" and "abi_call" in source:
        for n in range(1, 7):
            if f"abi_call{n}!" in source and abi_macro(n):
                source = re.sub(
                    rf"(?<![\w.:])abi_call{n}!", f"platform::call{n}", source
                )
    calls = list(
        re.finditer(
            r"(?<![\w.:])((?:crate::)?platform::)?(call[0-8])\s*"
            r"\(\s*(0x[0-9a-fA-F_]+|[A-Z][A-Z0-9_]*|"
            r"platform::rel\(0x[0-9a-fA-F_]+usize\))\s*([,)])",
            source,
        )
    )
    found = []
    for call in reversed(calls):
        addr = call[3]
        if addr.startswith("platform::rel("):
            placeholder = int(addr[len("platform::rel(") : -6], 16)
            if not rel or placeholder not in rel:
                return ""
            found.append(rel[placeholder])
        else:
            if not addr.startswith("0x"):
                if re.search(rf"\b{addr}\b\s*(?::|=)", source):
                    return ""
                local = address_constants(module)
                if addr not in local and parent:
                    local = address_constants(parent)
                addr = local.get(addr)
                if not addr:
                    return ""
            if rel and int(addr, 16) in rel.values():
                return ""
            found.append(int(addr, 16))
        if (call[2] == "call0") != (call[4] == ")"):
            return ""
        if call[1] != "crate::platform::":
            binding = "self" if call[1] else call[2]
            if not imports_platform(module, binding):
                return ""
            if not call[1] and re.search(
                rf"\b{binding}\b(?!\s*\()", source[: call.start()]
            ):
                return ""
        source = source[: call.start()] + source[call.end(2) :]
    # Match multiplicities too. A tail may have exactly one call, while
    # the framed wrappers can contain several BLs to the same leaf.
    return source if found and sorted(found) == sorted(targets) else ""


@cache
def save_offsets():
    """Pin the save slot byte, four-enemy row and 42-course row arithmetic."""
    module = "game_data::mj2d_game"
    text = module_text(module)
    block = re.search(r"(?ms)^impl DMj2dGame \{.*?^}", text)
    return (
        block is not None
        and "const MAP_ENEMIES: u32 = 4;" in text
        and "const COURSES_PER_WORLD: u32 = 42;" in text
        and " ".join(functions(module).get("save", "").split())
        == "fn save(record: usize) -> DMj2dGame { DMj2dGame::at(record) }"
        and reviewed(
            block[0],
            "f00bfcb0279b37ed13ca696bb11178c226fa2ab391e6da97f4c07af3a2013e59",
        )
    )


def rust_integer(path, depth=0, source=None, *, targets=None, rel=None):
    """Restrict Rust to integer helpers, guest memory and checked layout accessors."""
    module, _, name = path.rpartition("::")
    if source is None:
        source = functions(module).get(name, "")
    if targets is not None:
        source = integer_call_args(module, source, targets, rel)
    # Generated call_<callee>_<entry> is a declaration, not an indirect
    # call. Keep the entire signature and every reference in the body.
    if re.fullmatch(r"call_[0-9a-f]{8}_[0-9a-f]{8}", name):
        source = source.replace(f"fn {name}(", "fn wrapper(", 1)
    if (
        not source
        or depth > 2
        or re.search(
            r"\bf(?:32|64)\b|\bfprs?\b|\b(?:asm|unsafe)\s*\{|/\*|\w+\s*!\s*[({[]|\d+\.\d+|"
            r"\bwhile\s+true|\bas\s+\*|\b(?:while|loop)\b[^{]*\{\s*\}|"
            r"\b(?:call\w*|guest_\w+|transmute)\b|::\s*<|[)\]]\s*\(",
            source,
        )
    ):
        return False
    body = source.partition("{")[2]
    # These are bindings, not calls. Keep checking the entire initializer.
    if module == "runtime::dvd" and name.startswith("gx_"):
        body = re.sub(r"\blet\s*\(\s*\w+\s*,\s*\w+\s*\)\s*=", "let pair =", body)
    if path == "runtime::input::gki_update_timer_list":
        body = body.replace("#[allow(unused_assignments)]", "")
    # Only accept a view method if its receiver is known, not just its name.
    views = dict(re.findall(r"let\s+(\w+)\s*=\s*(?:\w+::)*(\w+)::at\(", body))
    for m in re.finditer(r"\b(\w+)\s*\(", body):
        fn = m[1]
        if fn in {"if", "while", "match", "return", "as", "in"}:
            continue
        prefix = body[: m.start()].rstrip()
        if fn == "at":
            view = re.search(r"(\w+)::$", prefix)
            if view and view[1] in accessors()[1]:
                continue
            return False
        if prefix.endswith("."):
            if (
                module == "game_data::mj2d_game"
                and fn in {"byte_at", "world_byte_at", "course_flags_at"}
                and re.search(r"(?<![\w.:])save\(record\)\.$", prefix)
                and save_offsets()
            ):
                continue
            if path == "runtime::cpp::copy_longs_unaligned" and fn == "checked_shr":
                continue
            if re.fullmatch(
                r"wrapping_(?:add|add_signed|sub|mul|neg|abs|shl|shr)|leading_zeros|trailing_zeros|rotate_(?:left|right)|clamp|min|max|checked_rem|checked_div|checked_shl|checked_shr|unsigned_abs|unwrap_or|count_ones",
                fn,
            ):
                continue
            # Resolve one embedded layout view, never a method by name alone.
            methods, _, fields = accessors()
            chain = re.search(r"\.(\w+)\(\)\s*\.$", prefix)
            receiver = re.search(
                r"(\w+)::at\((?:[^();]|\([^();]*\))*\)\s*\.$|(\w+)\s*\.$",
                prefix[: chain.start() + 1] if chain else prefix,
            )
            if receiver:
                owner = receiver[1] or views.get(receiver[2])
                if chain:
                    owner = fields.get((owner, chain[1]))
                if (owner, fn) in methods or (owner, fn) in fields:
                    continue
            return False
        if re.fullmatch(r"(?:read|write)_[ui](?:8|16|32|64)|rel", fn) and (
            not prefix.endswith("::") or prefix.endswith("platform::")
        ):
            continue
        if fn == "from" and re.search(r"\b[ui](?:8|16|32|64|size)::$", prefix):
            continue
        # Fully qualified SDA references in DVD, OS and input helpers.
        # Follow the actual helper under the same recursion budget.
        if (
            fn == "sda"
            and re.search(r"(?<![\w:])crate::runtime::os::$", prefix)
            and rust_integer("runtime::os::sda", depth + 1)
        ):
            continue
        # Resolve only the imported SDA2 integer offset helper used to load
        # the GX state pointer. Keep both bodies under the normal depth cap.
        if (
            path == "runtime::dvd::gx_state_base"
            and fn == "sda2"
            and not prefix.endswith("::")
            and re.search(
                r"(?m)^use crate::runtime::os::\{[^{};]*\bsda2\s*[,}]",
                module_text(module),
            )
            and rust_integer("runtime::os::sda2", depth + 1)
        ):
            continue
        if (
            module == "player::player_base"
            and fn == "event_flag_word"
            and not prefix.endswith("::")
            and "use crate::game::player::*;" in module_text(module)
            and rust_integer("game::player::event_flag_word", depth + 1)
        ):
            continue
        if prefix.endswith("::") or not rust_integer(module + "::" + fn, depth + 1):
            return False
    return True


DISABLE, RESTORE = 0x801B1140, 0x801B1180


def paired_code(pc, code):
    """One disable and one restore. Every returning path carries unmodified r3."""
    words = list(struct.unpack(f">{len(code) // 4}I", code))
    while words and not words[-1]:
        words.pop()
    if not words or words[-1] != 0x4E800020:
        return False
    phase = 0
    edges = []
    for i, w in enumerate(words):
        op = w >> 26
        if w & 0xFC000003 == 0x48000001:
            target = pc + 4 * i + ((w & 0x3FFFFFC) ^ 0x2000000) - 0x2000000
            if phase == 2 or target != (DISABLE, RESTORE)[phase]:
                return False
            phase += 1
        elif op in (16, 18) and not w & 3:
            sign = 1 << (15 if op == 16 else 25)
            delta = ((w & (2 * sign - 4)) ^ sign) - sign
            edges.append((i, i + delta // 4))
        elif w == 0x4E800020:
            if phase != 2 or i != len(words) - 1:
                return False
        elif w in (0x7C0802A6, 0x7C0803A6):  # mflr/mtlr r0
            if phase != (0 if w == 0x7C0802A6 else 2):
                return False
        elif w & 0xFC1FFFFF == 0x7C0903A6:  # mtctr for counted loops
            continue
        elif op in INTEGER_OP or (op == 31 and (w >> 1) & 1023 in INTEGER_XO):
            # Reject even reads in RT/RA position. lmw can write r3 implicitly.
            if phase == 1 and (op == 46 or 3 in ((w >> 21) & 31, (w >> 16) & 31)):
                return False
        else:
            return False
    # Branches may target the call but may neither skip nor repeat it.
    calls = [i for i, w in enumerate(words) if w & 0xFC000003 == 0x48000001]
    return all(
        0 <= dst < len(words)
        and src != dst
        and all((src <= call) == (dst <= call) for call in calls)
        for src, dst in edges
    )


@cache
def msr_wrappers():
    """Rust OS wrappers call the two-instruction MSR accessors directly."""
    os = functions("runtime::os")
    expected = {
        "get_msr": "call1(0x801a_9b20, 0)",
        "set_msr": "call1(0x801a_9b30, msr);",
        "disable_interrupts": "let msr = get_msr(); set_msr(msr & !MSR_EE); u32::from(msr & MSR_EE != 0)",
        "restore_interrupts": (
            "let msr = get_msr(); if was_enabled != 0 { set_msr(msr | MSR_EE); } "
            "else { set_msr(msr & !MSR_EE); } u32::from(msr & MSR_EE != 0)"
        ),
    }
    return "const MSR_EE: u32 = 0x0000_8000;" in module_text("runtime::os") and all(
        " ".join(os.get(name, "").partition("{")[2][:-1].split()) == body
        for name, body in expected.items()
    )


def reviewed(source, digest):
    return hashlib.sha256(" ".join(source.split()).encode()).hexdigest() == digest


def paired_rust(path):
    module, _, name = path.rpartition("::")
    source = functions(module).get(name, "")
    text = module_text(module)
    # Match complete top-level statements. The same immutable binding must
    # reach Restore, with no intervening shadow, early return or callback.
    for m in re.finditer(r"(?m)^    let (\w+) = ([^\n;]+);$", source):
        token, expr = m.groups()
        if expr == "disable_interrupts()":
            if module != "runtime::os" and not re.search(
                r"use crate::runtime::os::\{[^}]*\bdisable_interrupts,[^}]*\brestore_interrupts[, ]",
                text,
            ):
                continue
            if not msr_wrappers():
                return False
            restore = rf"restore_interrupts\({token}\)"
        elif module == "runtime::os" and expr == "call0_ret(0x801b_1140)":
            # The guest-memory branch passes no arguments and returns r3.
            if not reviewed(
                functions(module).get("call0_ret", ""),
                "51cd951825ec7a207b4bf454a07e7a0aeca2144519e29ddc00ddc961ad7c3765",
            ):
                return False
            restore = rf"call1\(0x801b_1180, {token}\)"
        else:
            direct = re.fullmatch(
                r"(?:crate::)?platform::guest_fn!\((\w+), fn\(\) -> u32\)\(\)", expr
            )
            helper = re.fullmatch(r"(call0_u32|call0_word|call0_r)\((\w+)\)", expr)
            if helper:
                body = functions(module).get(helper[1], "").partition("{")[2]
                if not re.fullmatch(
                    r"\s*let (\w+) = crate::platform::guest_fn!\(addr, fn\(\) -> u32\);\s*\1\(\)\s*}",
                    body,
                ):
                    return False
            elif not direct:
                continue
            disable = helper[2] if helper else direct[1]
            constants = dict(
                re.findall(r"(?m)^const (\w+): usize = (0x[\da-fA-F_]+);", text)
            )
            if (
                constants.get(disable, disable)
                .removesuffix("usize")
                .replace("_", "")
                .lower()
                != "0x801b1140"
            ):
                return False
            restore = rf"(?:platform::)?call1\((\w+), {token}\)"
        # The console writer's single Restore precedes the sole return
        # inside its outer loop. Pin that reviewed control flow exactly.
        console = path == "resource::bres::nw4r_db_print_to_buffer" and reviewed(
            source, "171dc7a88665335d01c3ac8b3c6de0768abb0972e826b57b61a3465e4b2d3a2d"
        )
        indent = 12 if console else 4
        end = re.search(rf"(?m)^{' ' * indent}{restore};$", source)
        if not end or end.start() <= m.end():
            return False
        if (
            end.groups()
            and constants.get(end[1], end[1]).replace("_", "").lower() != "0x801b1180"
        ):
            return False
        before, middle = source[: m.start()], source[m.end() : end.start()]
        if (
            before.count("{") != before.count("}") + 1
            or (not console and middle.count("{") != middle.count("}"))
            or re.search(rf"\b(?:return|{token})\b|[?]", before + middle)
        ):
            return False
        body = before + middle + source[end.end() :]
        # Callback addresses stored as data only. Never accept an invocation.
        if re.search(r"\bcallback: (?:u32|usize)\b", before):
            body = re.sub(r"\bcallback\b(?!\s*\()", "address", body)
        body = re.sub(
            r"matches!\(\w+, (?:0x[\da-fA-F]+|\d+)(?: \| (?:0x[\da-fA-F]+|\d+))*\)",
            "true",
            body,
        )
        return rust_integer(path, source=body)
    return False


def hooks_at(sections):
    hooks = ROOT / "native-hooks/src"
    source = (hooks / "lib.rs").read_text(encoding="utf-8")
    denied = SLEEPERS.copy()
    for name in ("EXCLUDED", "DIRECT_ORIGINAL", "WRONG_RETURN"):
        denied.update(addresses(source, name))
    gated = addresses(source, "GATED")
    entries = {}
    # Reviewed nonstandard ABIs returning a pair via r4 or reading a
    # ninth integer argument from the stack. Never infer a hand ABI by PC.
    hand = {
        "bg_get_bg_check_buff": ("Pair", "stage::bg::bg_unit_cell_pair"),
        "d_rot_shake_init": ("Void", "engine::display::d_rot_shake_init_800df860"),
        "rt_div2u": ("Pair", "runtime::cpp::div2u"),
        "rt_div2i": ("Pair", "runtime::cpp::div2i"),
        "rt_mod2u": ("Pair", "runtime::cpp::mod2u"),
        "rt_mod2i": ("Pair", "runtime::cpp::mod2i"),
        "rt_shl2i": ("Pair", "runtime::cpp::shl2i"),
        "rt_shr2i": ("Pair", "runtime::cpp::shr2i"),
    }
    for addr, fn, kind in re.findall(r"\((0x\w+), (\w+), HandKind::(\w+)\)", source):
        pc = int(addr, 16)
        entries[pc] = None
        if fn not in hand or pc in denied or (not fn.startswith("rt_") and pc not in gated):
            continue
        expected, path = hand[fn]
        body = (
            source.split(f"fn {fn}(", 1)[1].split(") -> u32 {", 1)[1].split("\n}", 1)[0]
        )
        calls = set(re.findall(r"([\w:]+)\(", body))
        allowed = {
            "nsmbw::platform::with_guest_runtime",
            "nsmbw::" + path,
            "hle_os::set_native_r4",
            "nsmbw::platform::read_u16",
            "wrapping_add",
        }
        if (
            kind == expected
            and "nsmbw::" + path in calls
            and calls <= allowed
            and not re.search("fprs|f32|f64|unsafe|!", body)
        ):
            entries[pc] = 0, pc, path
    for file in sorted(hooks.glob("generated*.rs")):
        text = file.read_text(encoding="utf-8")
        adapters = dict(
            re.findall(r"fn (nx?_\w+)\([^{}]*\) -> u32 \{(.*?)\n}", text, re.DOTALL)
        )
        for addr, module, offset, adapter, kind in re.findall(
            r"\((0x\w+), (?:(\d+), (0x\w+), )?(nx?_\w+), Kind::(\w+)\)", text
        ):
            placeholder = int(addr, 16)
            mid = int(module or 0)
            off = int(offset, 16) if mid else placeholder
            pc = sections[mid][0] + off if mid else off
            rust = adapters.get(adapter, "").replace("let _ = (gprs, fprs);", "")
            paths = re.findall(r"nsmbw::([\w:]+)\(", rust)
            if (
                pc in entries
                or kind not in ("Void", "Word")
                or placeholder in denied
                or (
                    not mid
                    and file.stem == "generated_untabled"
                    and placeholder not in gated
                )
                or len(paths) != 2
                or paths[0] != "platform::with_guest_runtime"
                or re.search(r"\bfprs\b|\bf(?:32|64)\b|unsafe|guest_fn", rust)
            ):
                entries[pc] = None
            else:
                entries[pc] = mid, off, paths[1]
    return entries


def irq_helpers(segments, ram):
    # Match the same E1 SDK code as hle-os::interrupts, including the two
    # MSR accessors used by runtime::os instead of a guest Disable/Restore.
    expected = {
        DISABLE: (0x7C6000A6, 0x5464045E, 0x7C800124, 0x54638FFE, 0x4E800020),
        RESTORE: (
            0x2C030000,
            0x7C8000A6,
            0x4182000C,
            0x60858000,
            0x48000008,
            0x5485045E,
            0x7CA00124,
            0x54838FFE,
            0x4E800020,
        ),
        0x801A9B20: (0x7C6000A6, 0x4E800020),
        0x801A9B30: (0x7C600124, 0x4E800020),
    }
    for pc, words in expected.items():
        code = struct.pack(f">{len(words)}I", *words)
        off = pc - 0x80000000
        if ram[off : off + len(code)] != code or not any(
            base <= pc and data[pc - base : pc - base + len(code)] == code
            for base, data in segments
        ):
            return False
    return True


def linked_calls(pc, code):
    """Straight E1 LR frame with only direct calls to be proved separately."""
    words = list(struct.unpack(f">{len(code) // 4}I", code))
    while words and not words[-1]:
        words.pop()
    if len(words) < 8 or words[0] >> 16 != 0x9421 or words[1] != 0x7C0802A6:
        return []
    frame = 0x10000 - (words[0] & 0xFFFF)
    if (
        not 16 <= frame <= 0x400
        or frame % 8
        or words[-3:] != [0x7C0803A6, 0x38210000 + frame, 0x4E800020]
        or 0x90010004 + frame not in words[2:7]
        or 0x80010004 + frame not in words[-8:-3]
    ):
        return []
    saved = words.index(0x90010004 + frame)
    restored = words.index(0x80010004 + frame, len(words) - 8)
    targets = []
    # Keep instruction indices stable for the existing local-branch check.
    # Only the two LR moves and the direct BLs are accounted for here.
    words[1] = words[-3] = 0x60000000
    for i, word in enumerate(words[:-1]):
        if word & 0xFC000003 == 0x48000001:
            if not saved < i < restored:
                return []
            delta = ((word & 0x3FFFFFC) ^ 0x2000000) - 0x2000000
            targets.append(pc + 4 * i + delta)
            words[i] = 0x60000000
        elif word >> 26 in (16, 18):
            sign = 1 << (15 if word >> 26 == 16 else 25)
            delta = ((word & (2 * sign - 4)) ^ sign) - sign
            if not saved < i < restored or not saved < i + delta // 4 <= restored:
                return []
        elif word & 0xFC00FFFF == 0x4C000020:
            return []
    if not targets:
        return []
    try:
        if check_code(pc, struct.pack(f">{len(words)}I", *words)):
            return []
    except ValueError:
        return []
    return targets


def registry_lookup(path, targets, entries):
    """Two direct Rust calls, one inside in_frame. Pin the lookup and its callee."""
    module = "resource::registry::"
    lookups = {
        module + "f_manager_search_base_by_id": (
            0x80162C30,
            "f_li_mg_ba_search_node_by_id",
            "516ec5e5157387daec71684e985f8f22df9c81db4686d961694a31abd6320141",
        ),
        module + "f_manager_search_base_by_prof_name": (
            0x80163090,
            "f_tr_mg_ba_search_node_by_prof_name",
            "c1d34b915cc0e24e0c07cf44bbea783700f01e139929fb5c300b61ac37ce5e92",
        ),
    }
    if path not in lookups:
        return False
    pc, name, digest = lookups[path]
    return (
        targets == [pc]
        and entries[pc] == (0, pc, module + name)
        and reviewed(functions(module[:-2]).get(path[len(module) :], ""), digest)
    )


def analyze(args):
    segments = list(executable(args.elf.read_bytes()))
    ram = args.ram.read_bytes()
    sections = rel_sections(ram)
    entries = hooks_at(sections)
    names = {}
    for line in args.map.read_text(encoding="utf-8", errors="replace").splitlines():
        if line.strip():
            address, _, name = line.partition(" ")
            names[int(address, 16)] = name
    starts = sorted(names.keys() | entries.keys())
    ends = dict(pairwise(starts))
    # The final .init function abuts a string table, before the next symbol.
    ends[0x800046B4] = 0x800046E4
    leaves = {}
    calls = {}
    linked = {}
    pairs = {}
    aligned_tail = False
    irq_ok = irq_helpers(segments, ram)
    reasons = {}
    for pc, entry in entries.items():
        if not entry:
            reasons[pc] = "excluded or unverified adapter"
            continue
        mid, _, path = entry
        end = ends.get(pc, 0)
        if pc % 4 or end % 4 or end <= pc:
            reasons[pc] = "unknown extent"
            continue
        code = ram[pc - 0x80000000 : end - 0x80000000]
        if mid:
            if end > sections[mid][1] or pc not in names:
                reasons[pc] = "unmapped REL"
                continue
        elif not any(
            base <= pc < end <= base + len(data)
            and data[pc - base : end - base] == code
            for base, data in segments
        ):
            reasons[pc] = "outside ELF text or RAM mismatch"
            continue
        try:
            targets = check_code(pc, code)
        except ValueError as error:
            if not mid and irq_ok and paired_code(pc, code) and paired_rust(path):
                pairs[pc] = entry
                continue
            targets = linked_calls(pc, code)
            if targets:
                linked[pc] = targets
                continue
            reasons[pc] = str(error)
            continue
        # iosAllocAligned is exactly b __iosAlloc followed by alignment zeros.
        # Only this wrapper may tail-call the independently verified IRQ pair.
        if pc == 0x802260B0:
            wrapper = functions("runtime::bt").get("ios_alloc_aligned", "")
            aligned_tail = (
                entry == (0, pc, "runtime::bt::ios_alloc_aligned")
                and code == struct.pack(">4I", 0x4BFFFE00, 0, 0, 0)
                and targets == {0x80225EB0}
                and " ".join(wrapper.split())
                == "pub unsafe fn ios_alloc_aligned(pool: u32, size: u32, align: u32) "
                "-> usize { ios_alloc(pool, size, align) }"
            )
            if not aligned_tail:
                reasons[pc] = "unverified iosAllocAligned wrapper"
        elif pc == MEMMOVE:
            # Pin the byte loops and four platform::call3 sites. Each helper
            # must separately pass both the PPC and Rust leaf checks below.
            if (
                entry == (0, MEMMOVE, "runtime::cpp::memmove")
                and targets == COPY_LONGS.keys()
                and hashlib.sha256(code).hexdigest()
                == "980b1615106b525ae82d32792ac66ae13db8d7a16e45772f7fae96127a8a68a7"
                and reviewed(
                    functions("runtime::cpp").get("memmove", ""),
                    "17bcf11be6691ac73fb5823969dd8eb5cd4c3bc7862dcbd5f32e528c752e386e",
                )
            ):
                calls[pc] = targets
            else:
                reasons[pc] = "unverified memmove wrapper"
        elif not rust_integer(path):
            if len(targets) == 1:
                linked[pc] = list(targets)
            else:
                reasons[pc] = "unverified Rust"
        elif targets:
            calls[pc] = targets
        else:
            leaves[pc] = entry
    # Existing inline implementations still require direct leaves.
    shallow = {
        pc: entries[pc]
        for pc, targets in calls.items()
        if targets <= leaves.keys() and (pc != 0x800046B4 or targets == {0x80004600})
    }
    if MEMMOVE in shallow and any(
        leaves[target] != (0, target, "runtime::cpp::" + name)
        for target, name in COPY_LONGS.items()
    ):
        del shallow[MEMMOVE]
    # Build bottom-up from true leaves. Do not use IRQ pairs, inline
    # replacements or special memory wrappers as intermediate callees.
    # Each pass sees only the previous depths so cycles cannot bootstrap.
    proven = set(leaves)
    for _ in range(5):
        layer = set()
        for pc, targets in linked.items():
            if pc in proven or pc in reasons or not proven.issuperset(targets):
                continue
            mid, _, path = entries[pc]
            rel = {}
            for target in targets:
                module, offset, _ = entries[target]
                if module:
                    start, size = rel_text().get(module, (0, 0))
                    if module != mid or not 0 <= offset < size:
                        break
                    rel[start + offset] = target
            else:
                if rust_integer(path, targets=targets, rel=rel) or registry_lookup(
                    path, targets, entries
                ):
                    layer.add(pc)
                elif set(targets) <= leaves.keys() and rust_integer(path):
                    # Same as an inline tail replacement: the entire Rust
                    # body resolves without any guest calls. Never chain it.
                    shallow[pc] = entries[pc]
                else:
                    reasons[pc] = "unverified Rust"
        shallow.update((pc, entries[pc]) for pc in layer)
        proven.update(layer)
    if aligned_tail and pairs.get(0x80225EB0) == (
        0,
        0x80225EB0,
        "runtime::bt::ios_alloc",
    ):
        shallow[0x802260B0] = entries[0x802260B0]
    # Do not admit further callers of a paired body.
    return names, leaves, shallow | pairs, reasons


def render(verified):
    lines = [
        "// Generated by tools/check-fpu-leaves.py --write for E1. REL keys are section 1 offsets."
    ]
    for mid in sorted({m for m, _, _ in verified.values()}):
        label = f"REL_{mid}" if mid else "DOL"
        offsets = sorted(off for m, off, _ in verified.values() if m == mid)
        lines.extend(["#[rustfmt::skip]", f"pub(super) const {label}: &[u32] = &["])
        for i in range(0, len(offsets), 8):
            lines.append(
                "    " + ", ".join(f"0x{x:08x}" for x in offsets[i : i + 8]) + ","
            )
        lines.append("];")
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("elf", "ram", "map"):
        parser.add_argument(name, type=Path)
    parser.add_argument("profile", type=Path, nargs="?")
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    names, leaves, shallow, reasons = analyze(args)
    verified = leaves | shallow
    if {mid for mid, _, _ in verified.values()} != {
        0,
        1,
        2,
        3,
        4,
    } or SLEEPERS & verified.keys():
        raise ValueError("incomplete or unsafe list")
    print(
        f"{len(leaves)} leaves + {len(shallow)} shallow, {sum(not m for m, _, _ in verified.values())} DOL"
    )
    if args.profile:
        counts = {}
        for line in args.profile.read_text().splitlines():
            if line.startswith("F "):
                _, pc, count = line.split()
                counts[int(pc, 16)] = int(count)
        for pc in sorted(counts, key=counts.get, reverse=True):
            status = (
                "leaf"
                if pc in leaves
                else "shallow"
                if pc in shallow
                else reasons.get(pc, "unverified callee or missing hook")
            )
            print(f"{pc:08x} {counts[pc]:9} {status} {names.get(pc, '?')}")
        print(
            f"Listed skips: {sum(counts.get(a, 0) for a in verified)} / {sum(counts.values())}"
        )
    output = ROOT / "hle-os/src/fp_off.rs"
    table = render(verified)
    if args.write:
        output.write_text(table, encoding="utf-8")
    elif not output.exists() or output.read_text(encoding="utf-8") != table:
        raise SystemExit("FP-off table is stale; review before running with --write")


if __name__ == "__main__":
    main()
