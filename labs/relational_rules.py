"""Bounded Horn-clause search on a synthetic build graph."""
from itertools import product

N = 3
FULL = (1 << N) - 1
RULES = (
    "rebuild(X) :- artifact(X).",
    "rebuild(X) :- depends(X,Y), changed(Y).",
    "rebuild(X) :- depends(X,Y), depends(Y,Z), changed(Z).",
)


def covers(rows, changed):
    one = sum(1 << x for x in range(N) if rows[x] & changed)
    two = sum(1 << x for x in range(N) if rows[x] & one)
    return FULL, one, two


def learn(coverage, pos, neg):
    return next((i for i, c in enumerate(coverage)
                 if c & pos == pos and c & neg == 0), None)


def test():
    cases = 0
    for rows in product(range(FULL + 1), repeat=N):
        edges = {(x, y) for x, y in product(range(N), repeat=2)
                 if rows[x] >> y & 1}
        for changed in range(FULL + 1):
            reference = [set(range(N)),
                         {x for x, y in edges if changed >> y & 1},
                         {x for x, y in edges for u, z in edges
                          if y == u and changed >> z & 1}]
            coverage = covers(rows, changed)
            assert coverage == tuple(sum(1 << x for x in s) for s in reference)
            for labels in product(range(3), repeat=N):
                p = {x for x in range(N) if labels[x] == 1}
                n = {x for x in range(N) if labels[x] == 2}
                choices = [i for i, s in enumerate(reference)
                           if p <= s and s.isdisjoint(n)]
                assert learn(coverage, sum(1 << x for x in p),
                             sum(1 << x for x in n)) == min(choices, default=None)
                cases += 1
    print(f"Verified {cases} graph, change-set, and labeling fixtures.")


if __name__ == "__main__":
    test()
    choice = learn(covers((2, 4, 0), 4), 1, 6)
    assert choice == 2
    print(RULES[choice])
