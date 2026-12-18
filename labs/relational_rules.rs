const N: usize = 3;
const FULL: u8 = 7;
const RULES: [&str; 3] = [
    "rebuild(X) :- artifact(X).",
    "rebuild(X) :- depends(X,Y), changed(Y).",
    "rebuild(X) :- depends(X,Y), depends(Y,Z), changed(Z).",
];

fn covers(rows: [u8; N], changed: u8) -> [u8; 3] {
    let preimage = |bits| {
        rows.iter().enumerate().fold(0, |out, (x, &row)| {
            out | ((row & bits != 0) as u8) << x
        })
    };
    let one = preimage(changed);
    [FULL, one, preimage(one)]
}

fn learn(coverage: [u8; 3], pos: u8, neg: u8) -> Option<usize> {
    coverage.iter().position(|&c| c & pos == pos && c & neg == 0)
}

fn main() {
    let mut cases = 0;
    for a in 0..=FULL {
        for b in 0..=FULL {
            for c in 0..=FULL {
                let rows = [a, b, c];
                let edge = |x: usize, y: usize| rows[x] >> y & 1 == 1;
                for changed in 0..=FULL {
                    let marked = |z: usize| changed >> z & 1 == 1;
                    let truth: [[bool; N]; 3] = [
                        [true; N],
                        std::array::from_fn(|x| (0..N).any(|y| edge(x, y) && marked(y))),
                        std::array::from_fn(|x| (0..N).any(|y| {
                            (0..N).any(|z| edge(x, y) && edge(y, z) && marked(z))
                        })),
                    ];
                    let coverage = covers(rows, changed);
                    for (i, v) in truth.iter().enumerate() {
                        for (x, &expected) in v.iter().enumerate() {
                            assert_eq!(coverage[i] >> x & 1 == 1, expected);
                        }
                    }
                    for encoded in 0..27 {
                        let labels = [encoded % 3, encoded / 3 % 3, encoded / 9];
                        let mask = |label| {
                            (0..N).filter(|&x| labels[x] == label)
                                .map(|x| 1u8 << x).sum()
                        };
                        let expected = truth.iter().position(|v| {
                            labels.iter().zip(v).all(|(&label, &yes)| {
                                match label { 1 => yes, 2 => !yes, _ => true }
                            })
                        });
                        assert_eq!(learn(coverage, mask(1), mask(2)), expected);
                        cases += 1;
                    }
                }
            }
        }
    }
    println!("Verified {cases} graph, change-set, and labeling fixtures.");
    let choice = learn(covers([2, 4, 0], 4), 1, 6);
    assert_eq!(choice, Some(2));
    println!("{}", RULES[choice.unwrap()]);
}
