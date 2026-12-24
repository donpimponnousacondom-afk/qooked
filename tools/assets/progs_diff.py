#!/usr/bin/env python3
"""Compare two progs.dat files by what they mean, not by their bytes, or disassemble functions of one.

usage: progs_diff.py OLD NEW            header, globals, fields, builtins, then functions whose code differs
       progs_diff.py --dis FILE NAME..  disassembly of the named functions

Addresses are replaced by names or constant values, so two compilers or two layouts can be compared.
"""
import struct, sys

OPS = """DONE MUL_F MUL_V MUL_FV MUL_VF DIV_F ADD_F ADD_V SUB_F SUB_V EQ_F EQ_V EQ_S EQ_E EQ_FNC
NE_F NE_V NE_S NE_E NE_FNC LE GE LT GT LOAD_F LOAD_V LOAD_S LOAD_ENT LOAD_FLD LOAD_FNC ADDRESS
STORE_F STORE_V STORE_S STORE_ENT STORE_FLD STORE_FNC STOREP_F STOREP_V STOREP_S STOREP_ENT
STOREP_FLD STOREP_FNC RETURN NOT_F NOT_V NOT_S NOT_ENT NOT_FNC IF IFNOT CALL0 CALL1 CALL2 CALL3
CALL4 CALL5 CALL6 CALL7 CALL8 STATE GOTO AND OR BITAND BITOR""".split()
HEAD = """version crc ofs_st n_st ofs_gd n_gd ofs_fd n_fd ofs_fn n_fn ofs_str n_str ofs_gl n_gl entityfields""".split()
TYPES = "void string float vector entity field function pointer".split()


class Progs:
    def __init__(self, path):
        d = open(path, "rb").read()
        h = self.h = dict(zip(HEAD, struct.unpack_from("<15i", d)))
        strs = d[h["ofs_str"]:h["ofs_str"] + h["n_str"]]
        self.s = lambda o: strs[o:strs.index(b"\0", o)].decode("latin1")
        rows = lambda f, o, n: [struct.unpack_from(f, d, h[o] + i * struct.calcsize(f)) for i in range(h[n])]
        self.st = rows("<Hhhh", "ofs_st", "n_st")
        self.fn = rows("<7i8B", "ofs_fn", "n_fn")
        self.gl = struct.unpack_from("<%di" % h["n_gl"], d, h["ofs_gl"])
        self.glf = struct.unpack_from("<%df" % h["n_gl"], d, h["ofs_gl"])
        T = lambda t: TYPES[t & 0x7fff] if t & 0x7fff < 8 else hex(t)
        self.globals = {self.s(n): (T(t), o & 0xffff) for t, o, n in rows("<HHi", "ofs_gd", "n_gd") if n and self.s(n)}
        self.fields = {self.s(n): (T(t), o) for t, o, n in rows("<HHi", "ofs_fd", "n_fd") if n and self.s(n)}
        self.at = {}
        for n, (t, o) in self.globals.items():
            if t == "vector" or o not in self.at or n < self.at[o]:
                self.at[o] = n
        self.field_at = {o: n for n, (t, o) in sorted(self.fields.items(), reverse=True)}
        # unnamed globals that code writes to are the compiler's temporaries
        self.temps = set()
        for op, x, y, z in self.st:
            n = OPS[op]
            if n.startswith("STORE_"): w, v = y, n.endswith("_V")
            elif op in (0, 43, 49, 50, 60, 61) or n.startswith(("STOREP", "CALL")): continue
            else: w, v = z, n.endswith("_V") and n[:3] not in ("EQ_", "NE_", "NOT") or n in ("MUL_FV", "MUL_VF")
            if n == "MUL_V": v = False
            self.temps.update(range(w & 0xffff, (w & 0xffff) + (3 if v else 1)))
        self.temps = {o for o in self.temps if o >= 28 and (o not in self.at or self.at[o].startswith("IMMEDIATE"))}
        self.funcs = {self.s(f[4]): f for f in self.fn[1:] if f[0] > 0}
        self.builtins = {self.s(f[4]): (-f[0], f[6]) for f in self.fn if f[0] < 0}

    def value(self, o, kind):
        i, f = self.gl[o], self.glf[o]
        if kind == "s" and 0 <= i < self.h["n_str"]: return repr(self.s(i))
        if kind == "fn" and 0 <= i < len(self.fn): return "&" + (self.s(self.fn[i][4]) or "#%d" % -self.fn[i][0])
        if kind == "fld": return "." + self.field_at.get(i, str(i))
        if kind == "v": return "'%g %g %g'" % self.glf[o:o + 3]
        if 0 < i < self.h["n_str"]: return repr(self.s(i))         # a string moves through STORE_F, too
        return "%g" % f if i == 0 or 1e-20 < abs(f) < 1e20 else "#%d" % i

    def name(self, f, o, kind):
        o &= 0xffff
        if o < 28: return "ret" if o < 4 else "parm%d" % ((o - 4) // 3) + ("" if (o - 4) % 3 == 0 else "+%d" % ((o - 4) % 3))
        if f[1] <= o < f[1] + f[2]: return "L"            # locals and temporaries: layout is the compiler's business
        if o in self.temps: return "T"
        n = self.at.get(o)
        if n and not n.startswith("IMMEDIATE") and self.globals[n][1] == o:
            t = self.globals[n][0]
            if t == "function" and kind == "fn": return self.value(o, "fn")
            if t == "field": return self.value(o, "fld")
            if n not in self.funcs: return n
        return self.value(o, kind)

    def dis(self, fname):
        f = self.funcs[fname]; out = []; i = f[0]
        ends = [g[0] for g in self.fn if g[0] > f[0]]
        end = min(ends) if ends else len(self.st)
        while i < end:
            op, a, b, c = self.st[i]; n = OPS[op]; i += 1
            if n == "DONE" and i == end: break
            suf = n.rsplit("_", 1)[-1]
            k = {"S": "s", "FNC": "fn", "V": "v", "FLD": "fld"}.get(suf, "f")
            if n == "GOTO": out.append("GOTO %+d" % a)
            elif n in ("IF", "IFNOT"): out.append("%s %s %+d" % (n, self.name(f, a, "f"), b))
            elif n.startswith("CALL"): out.append("%s %s" % (n, self.name(f, a, "fn")))
            elif n.startswith("LOAD") or n == "ADDRESS": out.append("%s %s %s -> %s" % (n, self.name(f, a, "f"), self.name(f, b, "fld"), self.name(f, c, k)))
            elif n.startswith("STORE"): out.append("%s %s -> %s" % (n, self.name(f, a, k), self.name(f, b, "f")))
            elif n == "STATE": out.append("STATE %s %s" % (self.name(f, a, "f"), self.name(f, b, "fn")))
            elif n in ("RETURN", "DONE"): out.append("%s %s" % (n, self.name(f, a, "f")) if a else n)
            elif n.startswith("NOT"): out.append("%s %s -> %s" % (n, self.name(f, a, k), self.name(f, c, "f")))
            else: out.append("%s %s %s -> %s" % (n, self.name(f, a, k), self.name(f, b, k), self.name(f, c, "f")))
        return out


def main():
    if sys.argv[1] == "--dis":
        p = Progs(sys.argv[2])
        for n in sys.argv[3:]: print(n + ":"); print("\n".join("    " + l for l in p.dis(n)))
        return
    a, b = Progs(sys.argv[1]), Progs(sys.argv[2])
    for k in HEAD:
        if not k.startswith("ofs"): print("%-13s %8d %8d%s" % (k, a.h[k], b.h[k], "" if a.h[k] == b.h[k] else "  *"))
    # system part: everything up to end_sys_globals and end_sys_fields must sit at the same place
    sysg = {n: v for n, v in a.globals.items() if v[1] < a.globals["end_sys_globals"][1]}
    print("system globals", len(sysg), "same place in both:", all(b.globals.get(n) == v for n, v in sysg.items()))
    print("fields", len(a.fields), len(b.fields), "same place:", sum(b.fields.get(n) == v for n, v in a.fields.items()),
          "gone:", sorted(set(a.fields) - set(b.fields)), "new:", sorted(set(b.fields) - set(a.fields)))
    nums = [{-f[0] for f in p.fn if f[0] < 0} for p in (a, b)]      # an optimising compiler drops the names
    print("builtin numbers same:", nums[0] == nums[1], sorted(nums[0] ^ nums[1]))
    ga, gb = ({n for n in p.globals if n not in p.funcs and n not in p.builtins and not n.startswith("IMMEDIATE")} for p in (a, b))
    print("globals gone:", sorted(ga - gb), "new:", sorted(gb - ga))
    print("functions gone:", sorted(set(a.funcs) - set(b.funcs)), "\nfunctions new:", sorted(set(b.funcs) - set(a.funcs)))
    differ = [n for n in a.funcs if n in b.funcs and a.dis(n) != b.dis(n)]
    print("functions with the same code: %d, other code: %d" % (len(set(a.funcs) & set(b.funcs)) - len(differ), len(differ)))
    print("   ", " ".join(sorted(differ)[:400]))


if __name__ == "__main__":
    main()
