"""Synthetic standard-signal coalescing, without real signal APIs."""
from itertools import product

EVENTS = "B U a b".split()

def simulator(trace):
    blocked = False
    pending = set()
    delivered = []
    for e in trace:
        if e == "B":
            blocked = True
        elif e == "U":
            if blocked:
                delivered += sorted(pending)
                pending.clear()
            blocked = False
        elif blocked:
            pending.add(e)
        else:
            delivered.append(e)
    return "".join(delivered), "".join(sorted(pending))

def oracle(trace):
    # Locate unblocked stretches and reconstruct each blocked interval.
    delivered = ""
    t = 0
    while t < len(trace):
        e = trace[t]
        if e != "B":
            delivered += e if e != "U" else ""
            t += 1
            continue
        end = next((i for i in range(t + 1, len(trace)) if trace[i] == "U"), len(trace))
        interval = trace[t + 1:end]
        unique = "".join(name for name in ("a", "b") if name in interval)
        if end == len(trace):
            return delivered, unique
        delivered += unique
        t = end + 1
    return delivered, ""

def main():
    assert simulator("B a a b U a".split()) == ("aba", "")
    assert simulator("B a a B b".split()) == ("", "ab")
    cases = 0
    for n in range(8):
        for trace in product(EVENTS, repeat=n):
            assert simulator(trace) == oracle(trace)
            cases += 1
    print("coalesced_then_delivered=aba")
    print("pending_while_blocked=ab")
    print(f"trace_cases={cases}")

if __name__ == "__main__":
    main()
