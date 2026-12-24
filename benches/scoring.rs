//! NFR-P1: decode a result code, score it and build the explanations.

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use rust_sorting_hat::domain::{Domain, code, scoring::score, testdata};

fn decode_and_score(c: &mut Criterion) {
    let domain = Domain::load().expect("the data files are valid");
    let cases = [
        ("standard", testdata::serpent(&domain)),
        ("extended", testdata::x_serpent(&domain)),
    ];

    let mut group = c.benchmark_group("decode_and_score");
    for (name, answers) in cases {
        let code = code::encode(&answers);
        group.bench_function(name, |b| {
            b.iter(|| code::decode(black_box(&code)).map(|answers| score(&domain, &answers)));
        });
    }
    group.finish();
}

criterion_group!(benches, decode_and_score);
criterion_main!(benches);
