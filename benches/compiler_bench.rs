use criterion::{criterion_group, criterion_main, Criterion};

fn bench_lexer(c: &mut Criterion) {
    let source = "consciousness Test { workspace: global<tensor[64]> }";
    c.bench_function("lexer_simple", |b| {
        b.iter(|| neurolang::lexer::tokenize(source))
    });
}

fn bench_compile(c: &mut Criterion) {
    let source = "";
    c.bench_function("compile_empty", |b| {
        b.iter(|| neurolang::compile(source))
    });
}

criterion_group!(benches, bench_lexer, bench_compile);
criterion_main!(benches);
