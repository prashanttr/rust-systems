use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use seqlist::{Sequence, SinglyLinkedList};
use std::{hint::black_box};

fn bench_push_front(c: &mut Criterion) {
    let mut group = c.benchmark_group("push_front");
    for n in [100, 1_000, 10_000] {
        group.bench_with_input(BenchmarkId::new("list", n), &n, |b, &n| {
            b.iter(|| {
                let mut list = SinglyLinkedList::new();
                for i in 0..n {
                    list.push_front(black_box(i));
                }
                list
            })
        });
        group.bench_with_input(BenchmarkId::new("vec", n), &n, |b, &n| {
            b.iter(|| {
                let mut v = Vec::new();
                for i in 0..n {
                    v.push_front(black_box(i));
                }
                v
            })
        });
    }
    group.finish();
}

fn bench_iter(c: &mut Criterion) {
    let mut group = c.benchmark_group("iter");
    for n in [100, 1_000, 10_000] {
        group.bench_with_input(BenchmarkId::new("list", n), &n, |b, &n| {
            let list: SinglyLinkedList<u64> = (0..n).collect();
            b.iter(|| black_box(&list).iter().sum::<u64>())
        });
        group.bench_with_input(BenchmarkId::new("vec", n), &n, |b, &n| {
            let v: Vec<u64> = (0..n).collect();
            b.iter(|| black_box(&v).iter().sum::<u64>())
        });
    }
    group.finish();
}

criterion_group!(benches, bench_push_front, bench_iter);
criterion_main!(benches);