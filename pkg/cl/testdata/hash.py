# python3 -I hash.py trace.txt: the number that src/trace_tests.blood expects for a trace of the reference build (tools/parity).
import sys

h = 0xCBF29CE484222325
for line in open(sys.argv[1]):
    f = line.split()
    if f[0] == "C":  # frame, time, signon, visible things, lights, statistics, random number
        line = " ".join([f[0], f[1], f[2], f[3], f[10], f[12], f[15], f[17]])
    elif f[0] != "N" or f[2] not in ("start", "static"):
        continue
    for b in (line.strip() + "\n").encode():
        h = (h ^ b) * 0x100000001B3 % 2**64
print(hex(h))
