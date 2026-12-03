"""KFig language: lexer + parser.

A .kfig file is a list of one-line statements (plus indented `for` blocks).
Everything is an expression; the parser only classifies statements into
  figure / param / fundef / assign / fact / draw / annot
The parser never evaluates anything; see model.py for meaning.
"""
from __future__ import annotations
import re
from dataclasses import dataclass, field
from .errors import KFigError

# ---------------------------------------------------------------- AST
@dataclass
class Num:  v: float
@dataclass
class Str:  v: str
@dataclass
class Name: id: str
@dataclass
class Call:
    fn: str
    args: list
    kw: dict = field(default_factory=dict)
@dataclass
class BinOp:
    op: str
    a: object
    b: object
@dataclass
class Neg:  a: object
@dataclass
class Tuple_: items: list
@dataclass
class List_:  items: list
@dataclass
class Abs:  a: object
@dataclass
class Cmp:  # only inside piecewise / implicit curves / facts
    op: str
    a: object
    b: object

@dataclass
class Stmt:
    kind: str            # figure|param|fundef|assign|fact|draw
    line: int
    src: str
    name: str | None = None
    expr: object = None
    args: dict = field(default_factory=dict)
    mods: list = field(default_factory=list)
    soft: bool = False

MODIFIERS = {"dashed", "dotted", "bold", "thick", "thin", "arrow", "fill", "dark", "hidden",
             "nolabel", "gray", "white", "solid", "double", "triple", "leader", "sheet"}

# ---------------------------------------------------------------- lexer
TOK = re.compile(r"""
 (?P<ws>[ \t]+)
|(?P<num>\d+\.\d*|\.\d+|\d+)
|(?P<str>"(?:[^"\\]|\\.)*")
|(?P<id>[A-Za-z_\u0370-\u03ff][A-Za-z0-9_\u0370-\u03ff]*'*)
|(?P<op><=|>=|!=|==|\.\.|[-+*/^(),=<>\[\]|:;°∠⟂∥~])
""", re.X)

def lex(s, line):
    out, i = [], 0
    while i < len(s):
        m = TOK.match(s, i)
        if not m:
            raise KFigError(line, f"unexpected character {s[i]!r}", hint="allowed: names, numbers, \"strings\", ( ) [ ] , = < > + - * / ^ | :")
        i = m.end()
        k = m.lastgroup
        if k == "ws":
            continue
        v = m.group(k)
        if k == "str":
            v = v[1:-1].replace('\\"', '"')
        out.append((k, v))
    out.append(("end", None))
    return out

# ---------------------------------------------------------------- parser
class P:
    def __init__(self, toks, line):
        self.t, self.i, self.line = toks, 0, line
    def peek(self, k=0): return self.t[self.i + k]
    def nxt(self):
        t = self.t[self.i]; self.i += 1; return t
    def at(self, v): return self.peek()[1] == v and self.peek()[0] in ("op", "id")
    def eat(self, v):
        if not self.at(v):
            got = self.peek()[1]
            raise KFigError(self.line, f"expected {v!r} but found {got!r}")
        return self.nxt()

    # expr := sum
    def expr(self, in_abs=False):
        return self.sum(in_abs)
    def sum(self, in_abs=False):
        a = self.prod(in_abs)
        while self.peek()[1] in ("+", "-") and self.peek()[0] == "op":
            op = self.nxt()[1]; a = BinOp(op, a, self.prod(in_abs))
        return a
    def prod(self, in_abs=False):
        a = self.unary(in_abs)
        while True:
            k, v = self.peek()
            if k == "op" and v in ("*", "/"):
                self.nxt(); a = BinOp(v, a, self.unary(in_abs))
            elif k in ("id", "num") or (k == "op" and v == "(") or (k == "op" and v == "|" and not in_abs):
                # implicit multiplication: 2x, 2pi, 3sqrt(2), 2(x+1)
                if k == "id" and v in MODIFIERS: return a
                if k == "id" and v in ("in", "if", "else"): return a
                a = BinOp("*", a, self.unary(in_abs))
            else:
                return a
    def unary(self, in_abs=False):
        if self.at("-"): self.nxt(); return Neg(self.unary(in_abs))
        if self.at("+"): self.nxt(); return self.unary(in_abs)
        return self.power(in_abs)
    def power(self, in_abs=False):
        a = self.postfix(in_abs)
        if self.at("^"):
            self.nxt(); return BinOp("^", a, self.unary(in_abs))
        return a
    def postfix(self, in_abs=False):
        a = self.atom(in_abs)
        while True:
            k, v = self.peek()
            if k == "id" and v == "deg" or (k == "op" and v == "°"):
                self.nxt(); a = BinOp("*", a, Name("deg"))
            else:
                return a
    def atom(self, in_abs=False):
        k, v = self.nxt()
        if k == "num": return Num(float(v))
        if k == "str": return Str(v)
        if k == "op" and v == "∠":
            k2, v2 = self.nxt()
            return Call("angle", [Name(v2)])
        if k == "id":
            if self.at("("):
                self.nxt(); args, kw = self.arglist(")")
                return Call(v, args, kw)
            return Name(v)
        if k == "op" and v == "(":
            items, _ = self.arglist(")", allow_kw=False)
            if len(items) == 1: return items[0]
            return Tuple_(items)
        if k == "op" and v == "[":
            items, _ = self.arglist("]", allow_kw=False)
            return List_(items)
        if k == "op" and v == "|":
            e = self.expr(in_abs=True); self.eat("|")
            return Abs(e)
        raise KFigError(self.line, f"unexpected {v!r} in expression")
    def arglist(self, close, allow_kw=True):
        args, kw = [], {}
        if self.at(close): self.nxt(); return args, kw
        while True:
            if allow_kw and self.peek()[0] == "id" and self.peek(1)[1] == "=" and self.peek(1)[0] == "op":
                key = self.nxt()[1]; self.nxt(); kw[key] = self.cmpexpr()
            else:
                if kw:
                    raise KFigError(self.line, "positional argument after keyword argument")
                args.append(self.cmpexpr())
            if self.at(","): self.nxt(); continue
            self.eat(close); return args, kw
    def cmpexpr(self):
        a = self.expr()
        k, v = self.peek()
        if k == "op" and v in ("<", ">", "<=", ">=", "==", "!=", "="):
            # only meaningful in piecewise(cond: value) or curve(F = G); allow chained a<x<b
            self.nxt(); b = self.expr()
            c = Cmp("==" if v == "=" else v, a, b)
            k2, v2 = self.peek()
            if k2 == "op" and v2 in ("<", ">", "<=", ">="):
                self.nxt(); d = self.expr()
                c = Call("and", [c, Cmp(v2, b, d)])
            if self.at(":"):
                self.nxt(); val = self.expr()
                return Call("case", [c, val])
            return c
        if self.at(":"):  # `else: expr` style handled as case(True, ...)
            self.nxt(); val = self.expr(); return Call("case", [a, val])
        return a

    def mods(self):
        out = []
        while self.peek()[0] == "id" and self.peek()[1] in MODIFIERS:
            out.append(self.nxt()[1])
        return out

BUILTIN_FACTS = {"on", "perpendicular", "parallel", "horizontal", "vertical", "collinear",
                 "between", "touches", "above", "below", "leftof", "rightof", "ccw", "cw",
                 "opposite", "sameside", "inside", "outside", "ground", "equal", "concyclic", "distinct"}
ANNOTS = {"label", "nolabel", "hide", "dot", "hollow", "anglemark", "rightmark", "ticks",
          "guide", "xtick", "ytick", "text", "show", "pose", "dimension"}
MEASURES = {"angle", "x", "y", "z", "dist", "area", "slope", "radius", "length"}

def parse_line(src, line):
    toks = lex(src, line)
    if toks[0][0] == "end": return None
    p = P(toks, line)
    k, v = p.peek()
    if k == "id" and v == "figure":
        p.nxt(); mode = "plane"; args = {}
        if p.peek()[0] == "id" and p.peek(1)[1] != "=" and p.peek()[1] in ("plane", "space"):
            mode = p.nxt()[1]
        elif p.peek()[0] == "id" and p.peek(1)[1] != "=" and p.peek()[1] not in ("mirror",):
            mode = p.nxt()[1]
        while p.peek()[0] != "end":
            key = p.nxt()[1]
            if not p.at("="): args[key] = Num(1.0)        # bare flag: `figure space … mirror`
            else: p.eat("="); args[key] = p.unary()
            if p.at(","): p.nxt()
        if mode not in ("plane", "space"):
            raise KFigError(line, f"figure mode must be plane or space, got {mode!r}")
        return Stmt("figure", line, src, name=mode, args=args)
    if k == "id" and v == "param":
        p.nxt(); name = p.nxt()[1]; p.eat("in")
        opn = p.nxt()[1]
        lo = p.expr(); p.eat(","); hi = p.expr(); cls = p.nxt()[1]
        if opn not in "([" or cls not in ")]":
            raise KFigError(line, "param syntax: param t in (lo, hi)")
        args = {"lo": lo, "hi": hi}
        if p.at("~"):          # `param t in (0, 1) ~ 0.6`: the value the figure depicts (a soft preference)
            p.nxt(); args["approx"] = p.expr()
        if p.peek()[0] != "end":
            raise KFigError(line, f"unexpected {p.peek()[1]!r} after param range", hint="param t in (lo, hi) [~ drawn_value]")
        return Stmt("param", line, src, name=name, args=args)
    soft = False
    if k == "id" and v == "prefer":
        p.nxt(); soft = True
    e = p.cmpexpr() if True else None
    mods = p.mods()
    if p.peek()[0] != "end":
        raise KFigError(line, f"unexpected {p.peek()[1]!r}", hint="one statement per line; modifiers (dashed, bold, fill, hidden, arrow ...) go at the end")
    if isinstance(e, Cmp):
        a = e.a
        if e.op == "==" and isinstance(a, Name) and not soft:
            return Stmt("assign", line, src, name=a.id, expr=e.b, mods=mods)
        if (e.op == "==" and isinstance(a, Call) and len(a.args) == 1 and isinstance(a.args[0], Name)
                and a.fn not in MEASURES and a.args[0].id[0].islower() and not soft):
            return Stmt("fundef", line, src, name=a.fn, expr=e.b, args={"var": a.args[0].id}, mods=mods)
        return Stmt("fact", line, src, expr=e, soft=soft)
    if isinstance(e, Call) and e.fn in BUILTIN_FACTS:
        return Stmt("fact", line, src, expr=e, soft=soft, mods=mods)
    if soft:
        raise KFigError(line, "`prefer` must be followed by a fact, e.g. prefer angle(B, A, C) = 50deg")
    if isinstance(e, Call) and e.fn in ANNOTS:
        return Stmt("annot", line, src, name=e.fn, expr=e, mods=mods)
    return Stmt("draw", line, src, expr=e, mods=mods)

# ---------------------------------------------------------------- program: comments, for-loops
def _interp(text, env):
    """Replace {expr} where expr uses only loop variables, integers and + - * / ( ). TeX braces are left alone."""
    if not env: return text
    def rep(m):
        expr = m.group(1)
        names = re.findall(r"[A-Za-z_]\w*", expr)
        if not names or any(n not in env for n in names) or not re.fullmatch(r"[\w\s+\-*/()]+", expr):
            return m.group(0)
        val = eval(expr, {"__builtins__": {}}, dict(env))
        return str(int(val)) if float(val).is_integer() else str(val)
    return re.sub(r"\{([^{}]+)\}", rep, text)

def _expand(lines, env, out):
    i = 0
    while i < len(lines):
        no, raw = lines[i]
        s = raw.split("#", 1)[0].rstrip()
        if not s.strip():
            i += 1; continue
        ind = len(s) - len(s.lstrip())
        st = s.strip()
        m = re.match(r"for\s+([a-z]\w*)\s+in\s+(.+?)\.\.(.+?)\s*:\s*$", st)
        if m:
            var = m.group(1)
            try:
                lo = int(eval(_interp(m.group(2), env), {"__builtins__": {}}, dict(env)))
                hi = int(eval(_interp(m.group(3), env), {"__builtins__": {}}, dict(env)))
            except Exception:
                raise KFigError(no, "for-loop bounds must be integers, e.g. for k in 1..3:")
            body = []; j = i + 1
            while j < len(lines):
                s2 = lines[j][1].split("#", 1)[0].rstrip()
                if s2.strip() and len(s2) - len(s2.lstrip()) <= ind: break
                body.append(lines[j]); j += 1
            if not body: raise KFigError(no, "empty for-loop body (indent the body lines)")
            for kv in range(lo, hi + 1):
                _expand(body, {**env, var: kv}, out)
            i = j; continue
        try:
            text = _interp(st, env)
        except KFigError as e:
            e.line = no; raise
        if env:   # loop variables are also plain numbers in expressions:  (k pi/6, 0, 0)
            parts = re.split(r'("(?:[^"\\]|\\.)*")', text)
            for var, val in env.items():
                parts = [p if p.startswith('"') else re.sub(r"(?<![\w'])%s(?![\w'])" % re.escape(var), str(val), p) for p in parts]
            text = "".join(parts)
        for part in text.split(";"):
            if part.strip(): out.append((no, part.strip(), dict(env)))
        i += 1

def parse_program(text):
    lines = list(enumerate(text.splitlines(), 1))
    flat = []
    _expand(lines, {}, flat)
    stmts = []
    for no, s, env in flat:
        st = parse_line(s, no)
        if st: stmts.append(st)
    return stmts
